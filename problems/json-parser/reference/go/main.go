package main

import (
	"fmt"
	"io"
	"os"
	"sort"
	"strings"
)

const maxDepth = 64

type malformed struct{ index int }

func (m malformed) Error() string {
	return fmt.Sprintf("malformed at %d", m.index)
}

type parser struct {
	text []rune
	pos  int
}

func main() {
	data, err := io.ReadAll(os.Stdin)
	if err != nil {
		return
	}
	p := &parser{text: []rune(string(data))}
	output, err := p.document()
	if err != nil {
		line, column := position(p.text, err.(malformed).index)
		fmt.Printf("error %d %d\n", line, column)
		return
	}
	fmt.Println(output)
}

func position(text []rune, index int) (int, int) {
	line := 1
	last := -1
	for i := 0; i < index; i++ {
		if text[i] == '\n' {
			line++
			last = i
		}
	}
	return line, index - last
}

func (p *parser) error() error {
	return malformed{index: p.pos}
}

func (p *parser) failAt(index int) error {
	return malformed{index: index}
}

func (p *parser) peek() (rune, bool) {
	if p.pos < len(p.text) {
		return p.text[p.pos], true
	}
	return 0, false
}

func (p *parser) skip() {
	for {
		ch, ok := p.peek()
		if !ok || (ch != ' ' && ch != '\t' && ch != '\n' && ch != '\r') {
			return
		}
		p.pos++
	}
}

func (p *parser) document() (string, error) {
	p.skip()
	value, err := p.value(0)
	if err != nil {
		return "", err
	}
	p.skip()
	if p.pos != len(p.text) {
		return "", p.error()
	}
	return value, nil
}

func (p *parser) value(depth int) (string, error) {
	ch, ok := p.peek()
	if !ok {
		return "", p.error()
	}
	switch ch {
	case '{':
		return p.object(depth + 1)
	case '[':
		return p.array(depth + 1)
	case '"':
		text, err := p.string()
		if err != nil {
			return "", err
		}
		return quote(text), nil
	case 't':
		if err := p.literal("true"); err != nil {
			return "", err
		}
		return "true", nil
	case 'f':
		if err := p.literal("false"); err != nil {
			return "", err
		}
		return "false", nil
	case 'n':
		if err := p.literal("null"); err != nil {
			return "", err
		}
		return "null", nil
	}
	if ch == '-' || (ch >= '0' && ch <= '9') {
		return p.number()
	}
	return "", p.error()
}

func (p *parser) literal(word string) error {
	for _, expected := range word {
		ch, ok := p.peek()
		if !ok || ch != expected {
			return p.error()
		}
		p.pos++
	}
	return nil
}

func (p *parser) digits() bool {
	first := p.pos
	for {
		ch, ok := p.peek()
		if !ok || ch < '0' || ch > '9' {
			return p.pos > first
		}
		p.pos++
	}
}

func (p *parser) number() (string, error) {
	start := p.pos
	if ch, ok := p.peek(); ok && ch == '-' {
		p.pos++
	}
	ch, ok := p.peek()
	if ok && ch == '0' {
		p.pos++
	} else if ok && ch >= '1' && ch <= '9' {
		p.pos++
		for {
			ch, ok := p.peek()
			if !ok || ch < '0' || ch > '9' {
				break
			}
			p.pos++
		}
	} else {
		return "", p.error()
	}
	if ch, ok := p.peek(); ok && ch == '.' {
		p.pos++
		if !p.digits() {
			return "", p.error()
		}
	}
	if ch, ok := p.peek(); ok && (ch == 'e' || ch == 'E') {
		p.pos++
		if ch, ok := p.peek(); ok && (ch == '+' || ch == '-') {
			p.pos++
		}
		if !p.digits() {
			return "", p.error()
		}
	}
	return string(p.text[start:p.pos]), nil
}

func (p *parser) string() (string, error) {
	p.pos++
	var out []rune
	for {
		ch, ok := p.peek()
		if !ok {
			return "", p.error()
		}
		if ch == '"' {
			p.pos++
			return string(out), nil
		}
		if ch == '\\' {
			escape := p.pos
			p.pos++
			ch, ok = p.peek()
			if !ok {
				return "", p.error()
			}
			switch ch {
			case '"', '\\', '/':
				out = append(out, ch)
				p.pos++
			case 'b':
				out = append(out, '\b')
				p.pos++
			case 'f':
				out = append(out, '\f')
				p.pos++
			case 'n':
				out = append(out, '\n')
				p.pos++
			case 'r':
				out = append(out, '\r')
				p.pos++
			case 't':
				out = append(out, '\t')
				p.pos++
			case 'u':
				decoded, err := p.unicodeEscape(escape)
				if err != nil {
					return "", err
				}
				out = append(out, decoded)
			default:
				return "", p.error()
			}
			continue
		}
		if ch < 0x20 {
			return "", p.error()
		}
		out = append(out, ch)
		p.pos++
	}
}

func (p *parser) hexUnit() (rune, error) {
	p.pos++
	var value rune
	for i := 0; i < 4; i++ {
		ch, ok := p.peek()
		if !ok {
			return 0, p.error()
		}
		digit := -1
		switch {
		case ch >= '0' && ch <= '9':
			digit = int(ch - '0')
		case ch >= 'a' && ch <= 'f':
			digit = int(ch-'a') + 10
		case ch >= 'A' && ch <= 'F':
			digit = int(ch-'A') + 10
		}
		if digit < 0 {
			return 0, p.error()
		}
		value = value*16 + rune(digit)
		p.pos++
	}
	return value, nil
}

func (p *parser) unicodeEscape(escape int) (rune, error) {
	value, err := p.hexUnit()
	if err != nil {
		return 0, err
	}
	if value >= 0xD800 && value <= 0xDBFF {
		if ch, ok := p.peek(); ok && ch == '\\' && p.pos+1 < len(p.text) && p.text[p.pos+1] == 'u' {
			p.pos++
			low, err := p.hexUnit()
			if err != nil {
				return 0, err
			}
			if low >= 0xDC00 && low <= 0xDFFF {
				return 0x10000 + (value-0xD800)<<10 + (low - 0xDC00), nil
			}
		}
		return 0, p.failAt(escape)
	}
	if value >= 0xDC00 && value <= 0xDFFF {
		return 0, p.failAt(escape)
	}
	return value, nil
}

type member struct {
	key   string
	value string
}

func (p *parser) object(depth int) (string, error) {
	if depth > maxDepth {
		return "", p.error()
	}
	p.pos++
	var members []member
	seen := make(map[string]bool)
	p.skip()
	if ch, ok := p.peek(); ok && ch == '}' {
		p.pos++
		return "{}", nil
	}
	for {
		p.skip()
		if ch, ok := p.peek(); !ok || ch != '"' {
			return "", p.error()
		}
		keyStart := p.pos
		key, err := p.string()
		if err != nil {
			return "", err
		}
		if seen[key] {
			return "", p.failAt(keyStart)
		}
		seen[key] = true
		p.skip()
		if ch, ok := p.peek(); !ok || ch != ':' {
			return "", p.error()
		}
		p.pos++
		p.skip()
		value, err := p.value(depth)
		if err != nil {
			return "", err
		}
		members = append(members, member{key: key, value: value})
		p.skip()
		ch, ok := p.peek()
		if ok && ch == ',' {
			p.pos++
			continue
		}
		if ok && ch == '}' {
			p.pos++
			break
		}
		return "", p.error()
	}
	sort.Slice(members, func(i, j int) bool { return members[i].key < members[j].key })
	var out strings.Builder
	out.WriteByte('{')
	for i, item := range members {
		if i > 0 {
			out.WriteByte(',')
		}
		out.WriteString(quote(item.key))
		out.WriteByte(':')
		out.WriteString(item.value)
	}
	out.WriteByte('}')
	return out.String(), nil
}

func (p *parser) array(depth int) (string, error) {
	if depth > maxDepth {
		return "", p.error()
	}
	p.pos++
	var items []string
	p.skip()
	if ch, ok := p.peek(); ok && ch == ']' {
		p.pos++
		return "[]", nil
	}
	for {
		p.skip()
		item, err := p.value(depth)
		if err != nil {
			return "", err
		}
		items = append(items, item)
		p.skip()
		ch, ok := p.peek()
		if ok && ch == ',' {
			p.pos++
			continue
		}
		if ok && ch == ']' {
			p.pos++
			break
		}
		return "", p.error()
	}
	var out strings.Builder
	out.WriteByte('[')
	for i, item := range items {
		if i > 0 {
			out.WriteByte(',')
		}
		out.WriteString(item)
	}
	out.WriteByte(']')
	return out.String(), nil
}

func quote(text string) string {
	var out strings.Builder
	out.WriteByte('"')
	for _, ch := range text {
		switch ch {
		case '"':
			out.WriteString("\\\"")
		case '\\':
			out.WriteString("\\\\")
		case '\b':
			out.WriteString("\\b")
		case '\f':
			out.WriteString("\\f")
		case '\n':
			out.WriteString("\\n")
		case '\r':
			out.WriteString("\\r")
		case '\t':
			out.WriteString("\\t")
		default:
			if ch < 0x20 {
				fmt.Fprintf(&out, "\\u%04x", ch)
			} else {
				out.WriteRune(ch)
			}
		}
	}
	out.WriteByte('"')
	return out.String()
}
