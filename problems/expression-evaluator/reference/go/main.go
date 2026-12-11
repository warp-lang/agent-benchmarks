package main

import (
	"fmt"
	"io"
	"os"
	"strconv"
	"strings"
)

type failure struct{ offset int }

func (f *failure) Error() string { return fmt.Sprintf("error %d", f.offset) }

func isDigit(c byte) bool { return c >= '0' && c <= '9' }

func isSpace(c byte) bool { return strings.IndexByte(" \t\r\n", c) >= 0 }

// parser scans the input on demand and builds the expression. The input's
// shape is judged before its arithmetic, so nothing is computed here: `1 2 $`
// reports the 2, and `10%0 %(*1)` reports the *.
type parser struct {
	text     string
	position int
	kind     string
	value    int64
	offset   int
}

func newParser(text string) (*parser, error) {
	p := &parser{text: text, kind: "end", offset: len(text) + 1}
	if err := p.advance(); err != nil {
		return nil, err
	}
	return p, nil
}

// advance reads the next token, skipping whitespace before it.
func (p *parser) advance() error {
	text := p.text
	for p.position < len(text) && isSpace(text[p.position]) {
		p.position++
	}
	if p.position == len(text) {
		p.kind, p.value, p.offset = "end", 0, len(text)+1
		return nil
	}
	character := text[p.position]
	if isDigit(character) {
		start := p.position
		for p.position < len(text) && isDigit(text[p.position]) {
			p.position++
		}
		value, err := strconv.ParseInt(text[start:p.position], 10, 64)
		if err != nil {
			return &failure{start + 1}
		}
		p.kind, p.value, p.offset = "number", value, start+1
		return nil
	}
	if character == '*' && strings.HasPrefix(text[p.position:], "**") {
		p.kind, p.offset = "**", p.position+1
		p.position += 2
		return nil
	}
	if strings.IndexByte("()+-*/%", character) >= 0 {
		p.kind, p.offset = string(character), p.position+1
		p.position++
		return nil
	}
	return &failure{p.position + 1}
}

type node struct {
	kind   string // "number", "neg" or "binary"
	op     string
	offset int
	value  int64
	left   *node
	right  *node
}

func (p *parser) expression() (*node, error) {
	left, err := p.term()
	if err != nil {
		return nil, err
	}
	for p.kind == "+" || p.kind == "-" {
		operator, offset := p.kind, p.offset
		if err := p.advance(); err != nil {
			return nil, err
		}
		right, err := p.term()
		if err != nil {
			return nil, err
		}
		left = &node{kind: "binary", op: operator, offset: offset, left: left, right: right}
	}
	return left, nil
}

func (p *parser) term() (*node, error) {
	left, err := p.unary()
	if err != nil {
		return nil, err
	}
	for p.kind == "*" || p.kind == "/" || p.kind == "%" {
		operator, offset := p.kind, p.offset
		if err := p.advance(); err != nil {
			return nil, err
		}
		right, err := p.unary()
		if err != nil {
			return nil, err
		}
		left = &node{kind: "binary", op: operator, offset: offset, left: left, right: right}
	}
	return left, nil
}

func (p *parser) unary() (*node, error) {
	if p.kind == "-" {
		if err := p.advance(); err != nil {
			return nil, err
		}
		operand, err := p.unary()
		if err != nil {
			return nil, err
		}
		return &node{kind: "neg", left: operand}, nil
	}
	return p.power()
}

func (p *parser) power() (*node, error) {
	base, err := p.primary()
	if err != nil || p.kind != "**" {
		return base, err
	}
	offset := p.offset
	if err := p.advance(); err != nil {
		return nil, err
	}
	exponent, err := p.unary()
	if err != nil {
		return nil, err
	}
	return &node{kind: "binary", op: "**", offset: offset, left: base, right: exponent}, nil
}

func (p *parser) primary() (*node, error) {
	if p.kind == "number" {
		value := p.value
		return &node{kind: "number", value: value}, p.advance()
	}
	if p.kind == "(" {
		if err := p.advance(); err != nil {
			return nil, err
		}
		inner, err := p.expression()
		if err != nil {
			return nil, err
		}
		if p.kind != ")" {
			return nil, &failure{p.offset}
		}
		return inner, p.advance()
	}
	return nil, &failure{p.offset}
}

// powerOf raises base to a non-negative exponent by repeated squaring, so a
// large exponent costs no more time than a small one.
func powerOf(base int64, exponent uint64) int64 {
	result := int64(1)
	for exponent > 0 {
		if exponent&1 == 1 {
			result *= base
		}
		base *= base
		exponent >>= 1
	}
	return result
}

// evaluateNode is the node's value, left operand before right operand.
func evaluateNode(n *node) (int64, error) {
	switch n.kind {
	case "number":
		return n.value, nil
	case "neg":
		operand, err := evaluateNode(n.left)
		if err != nil {
			return 0, err
		}
		return -operand, nil
	}
	left, err := evaluateNode(n.left)
	if err != nil {
		return 0, err
	}
	right, err := evaluateNode(n.right)
	if err != nil {
		return 0, err
	}
	switch n.op {
	case "**":
		if right < 0 {
			return 0, &failure{n.offset}
		}
		return powerOf(left, uint64(right)), nil
	case "/", "%":
		if right == 0 {
			return 0, &failure{n.offset}
		}
		quotient := left / right
		if n.op == "/" {
			return quotient, nil
		}
		return left - quotient*right, nil
	case "+":
		return left + right, nil
	case "-":
		return left - right, nil
	}
	return left * right, nil
}

// evaluate returns "value" and the value, or "error" and the offset.
func evaluate(expression string) (string, int64) {
	p, err := newParser(expression)
	if err != nil {
		return "error", int64(err.(*failure).offset)
	}
	root, err := p.expression()
	if err != nil {
		return "error", int64(err.(*failure).offset)
	}
	if p.kind != "end" {
		return "error", int64(p.offset)
	}
	value, err := evaluateNode(root)
	if err != nil {
		return "error", int64(err.(*failure).offset)
	}
	return "value", value
}

func main() {
	input, _ := io.ReadAll(os.Stdin)
	kind, number := evaluate(string(input))
	if kind == "error" {
		fmt.Printf("error %d\n", number)
		return
	}
	fmt.Println(number)
}
