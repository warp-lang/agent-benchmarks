package main

import (
	"fmt"
	"io"
	"os"
	"strings"
)

const (
	alphabet = 128
	lineFeed = byte('\n')
)

const (
	opChar = iota
	opSplit
	opJump
	opBegin
	opEnd
	opMatch
)

type instruction struct {
	op    int
	x     int
	y     int
	table []bool
}

type program struct {
	instructions []instruction
}

func (p *program) emit(op, x, y int, table []bool) int {
	p.instructions = append(p.instructions, instruction{op: op, x: x, y: y, table: table})
	return len(p.instructions) - 1
}

func (p *program) link(pc, slot, target int) {
	if slot == 0 {
		p.instructions[pc].x = target
	} else {
		p.instructions[pc].y = target
	}
}

type outlet struct {
	pc   int
	slot int
}

type fragment struct {
	start int
	outs  []outlet
}

type parser struct {
	pattern string
	at      int
	program *program
}

func (p *parser) peek(offset int) byte {
	if p.at+offset >= len(p.pattern) {
		return 0
	}
	return p.pattern[p.at+offset]
}

func (p *parser) take() byte {
	char := p.pattern[p.at]
	p.at++
	return char
}

func (p *parser) alternative() fragment {
	first := p.concatenation()
	for p.peek(0) == '|' {
		p.take()
		second := p.concatenation()
		pc := p.program.emit(opSplit, first.start, second.start, nil)
		first = fragment{start: pc, outs: append(first.outs, second.outs...)}
	}
	return first
}

func (p *parser) concatenation() fragment {
	result := fragment{start: -1}
	for {
		char := p.peek(0)
		if char == 0 || char == '|' || char == ')' {
			break
		}
		atom := p.repetition()
		if result.start < 0 {
			result = atom
			continue
		}
		for _, out := range result.outs {
			p.program.link(out.pc, out.slot, atom.start)
		}
		result = fragment{start: result.start, outs: atom.outs}
	}
	if result.start < 0 {
		pc := p.program.emit(opJump, -1, -1, nil)
		return fragment{start: pc, outs: []outlet{{pc, 0}}}
	}
	return result
}

func (p *parser) repetition() fragment {
	result := p.atom()
	for {
		char := p.peek(0)
		if char != '*' && char != '+' && char != '?' {
			break
		}
		p.take()
		if char == '*' {
			result = p.star(result)
		} else if char == '+' {
			result = p.plus(result)
		} else {
			result = p.optional(result)
		}
	}
	return result
}

func (p *parser) atom() fragment {
	char := p.peek(0)
	switch char {
	case '(':
		p.take()
		inner := p.alternative()
		p.take()
		return inner
	case '.':
		p.take()
		table := full()
		table[lineFeed] = false
		pc := p.program.emit(opChar, -1, -1, table)
		return fragment{start: pc, outs: []outlet{{pc, 0}}}
	case '[':
		return p.characterClass()
	case '^':
		p.take()
		pc := p.program.emit(opBegin, -1, -1, nil)
		return fragment{start: pc, outs: []outlet{{pc, 0}}}
	case '$':
		p.take()
		pc := p.program.emit(opEnd, -1, -1, nil)
		return fragment{start: pc, outs: []outlet{{pc, 0}}}
	case '\\':
		p.take()
		return p.literal(p.take())
	}
	return p.literal(p.take())
}

func (p *parser) literal(char byte) fragment {
	table := make([]bool, alphabet)
	table[char] = true
	pc := p.program.emit(opChar, -1, -1, table)
	return fragment{start: pc, outs: []outlet{{pc, 0}}}
}

func (p *parser) characterClass() fragment {
	p.take()
	negated := p.peek(0) == '^'
	if negated {
		p.take()
	}
	table := make([]bool, alphabet)
	for p.peek(0) != ']' {
		low := p.classCharacter()
		if p.peek(0) == '-' {
			high := p.peek(1)
			if high != 0 && high != ']' {
				p.take()
				high = p.classCharacter()
				for code := int(low); code <= int(high); code++ {
					table[code] = true
				}
				continue
			}
		}
		table[low] = true
	}
	p.take()
	if negated {
		for code := range table {
			table[code] = !table[code]
		}
	}
	pc := p.program.emit(opChar, -1, -1, table)
	return fragment{start: pc, outs: []outlet{{pc, 0}}}
}

func (p *parser) classCharacter() byte {
	if p.peek(0) == '\\' {
		p.take()
	}
	return p.take()
}

func (p *parser) star(inner fragment) fragment {
	pc := p.program.emit(opSplit, inner.start, -1, nil)
	for _, out := range inner.outs {
		p.program.link(out.pc, out.slot, pc)
	}
	return fragment{start: pc, outs: []outlet{{pc, 1}}}
}

func (p *parser) plus(inner fragment) fragment {
	pc := p.program.emit(opSplit, inner.start, -1, nil)
	for _, out := range inner.outs {
		p.program.link(out.pc, out.slot, pc)
	}
	return fragment{start: inner.start, outs: []outlet{{pc, 1}}}
}

func (p *parser) optional(inner fragment) fragment {
	pc := p.program.emit(opSplit, inner.start, -1, nil)
	return fragment{start: pc, outs: append(inner.outs, outlet{pc, 1})}
}

func full() []bool {
	table := make([]bool, alphabet)
	for code := range table {
		table[code] = true
	}
	return table
}

func compile(pattern string) (*program, int, int) {
	p := &program{}
	scan := &parser{pattern: pattern, program: p}
	entry := p.emit(opSplit, 1, -1, nil)
	p.emit(opChar, 0, -1, full())
	root := scan.alternative()
	p.link(entry, 1, root.start)
	accept := p.emit(opMatch, -1, -1, nil)
	for _, out := range root.outs {
		p.link(out.pc, out.slot, accept)
	}
	return p, entry, accept
}

func closure(p *program, seeds []int, position, length int) []int {
	seen := make([]bool, len(p.instructions))
	stack := append([]int(nil), seeds...)
	alive := make([]int, 0, len(p.instructions))
	for len(stack) > 0 {
		pc := stack[len(stack)-1]
		stack = stack[:len(stack)-1]
		if seen[pc] {
			continue
		}
		seen[pc] = true
		inst := p.instructions[pc]
		switch inst.op {
		case opSplit:
			stack = append(stack, inst.x, inst.y)
		case opJump:
			stack = append(stack, inst.x)
		case opBegin:
			if position == 0 {
				stack = append(stack, inst.x)
			}
		case opEnd:
			if position == length {
				stack = append(stack, inst.x)
			}
		default:
			alive = append(alive, pc)
		}
	}
	return alive
}

// matches returns "match" or "no match".
func matches(pattern, subject string) string {
	p, entry, accept := compile(pattern)
	length := len(subject)
	alive := closure(p, []int{entry}, 0, length)
	for position := 0; ; position++ {
		for _, pc := range alive {
			if pc == accept {
				return "match"
			}
		}
		if position == length {
			break
		}
		char := subject[position]
		seeds := make([]int, 0, len(alive))
		for _, pc := range alive {
			inst := p.instructions[pc]
			if inst.op == opChar && inst.table[char] {
				seeds = append(seeds, inst.x)
			}
		}
		alive = closure(p, seeds, position+1, length)
	}
	return "no match"
}

func main() {
	data, err := io.ReadAll(os.Stdin)
	if err != nil {
		return
	}
	text := string(data)
	cut := strings.IndexByte(text, '\n')
	if cut < 0 {
		fmt.Println(matches(text, ""))
		return
	}
	pattern := text[:cut]
	subject := strings.TrimSuffix(text[cut+1:], "\n")
	fmt.Println(matches(pattern, subject))
}
