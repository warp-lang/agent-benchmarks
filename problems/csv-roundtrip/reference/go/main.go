package main

import (
	"bytes"
	"fmt"
	"io"
	"os"
	"strings"
)

const bom = '\ufeff'

func main() {
	data, err := io.ReadAll(os.Stdin)
	if err != nil {
		return
	}
	present, rows, err := parse([]rune(string(data)))
	if err != nil {
		return
	}
	canonical := serialize(rows)
	document := canonical
	if present {
		document = string(bom) + canonical
	}
	records := make([]string, len(rows))
	for i, fields := range rows {
		quoted := make([]string, len(fields))
		for j, field := range fields {
			quoted[j] = quote(field)
		}
		records[i] = "[" + strings.Join(quoted, ",") + "]"
	}
	var out strings.Builder
	out.WriteString(`{"bom":`)
	if present {
		out.WriteString("true")
	} else {
		out.WriteString("false")
	}
	out.WriteString(`,"rows":[`)
	out.WriteString(strings.Join(records, ","))
	out.WriteString(`],"serialized":`)
	out.WriteString(quote(canonical))
	out.WriteString(`,"roundtrip":`)
	if bytes.Equal([]byte(document), data) {
		out.WriteString("true")
	} else {
		out.WriteString("false")
	}
	out.WriteString("}")
	fmt.Println(out.String())
}

func parse(text []rune) (bool, [][]string, error) {
	present := len(text) > 0 && text[0] == bom
	if present {
		text = text[1:]
	}
	rows := [][]string{}
	pos := 0
	size := len(text)
	if size == 0 {
		return present, rows, nil
	}
	var fields []string
	for {
		if pos < size && text[pos] == '"' {
			pos++
			var collected []rune
			for {
				if pos >= size {
					return false, nil, fmt.Errorf("unterminated quoted field")
				}
				ch := text[pos]
				if ch == '"' {
					if pos+1 < size && text[pos+1] == '"' {
						collected = append(collected, '"')
						pos += 2
						continue
					}
					pos++
					break
				}
				collected = append(collected, ch)
				pos++
			}
			if pos < size && text[pos] != ',' && text[pos] != '\r' && text[pos] != '\n' {
				return false, nil, fmt.Errorf("character after a quoted field")
			}
			fields = append(fields, string(collected))
		} else {
			start := pos
			for pos < size {
				ch := text[pos]
				if ch == ',' || ch == '"' || ch == '\r' || ch == '\n' {
					break
				}
				pos++
			}
			if pos < size && text[pos] == '"' {
				return false, nil, fmt.Errorf("quote inside an unquoted field")
			}
			fields = append(fields, string(text[start:pos]))
		}
		if pos >= size {
			rows = append(rows, fields)
			break
		}
		ch := text[pos]
		if ch == ',' {
			pos++
			continue
		}
		if ch == '\r' {
			if pos+1 >= size || text[pos+1] != '\n' {
				return false, nil, fmt.Errorf("carriage return without a line feed")
			}
			pos += 2
		} else if ch == '\n' {
			pos++
		} else {
			return false, nil, fmt.Errorf("unexpected character")
		}
		rows = append(rows, fields)
		fields = nil
		if pos >= size {
			break
		}
	}
	return present, rows, nil
}

func serialize(rows [][]string) string {
	var out strings.Builder
	for _, fields := range rows {
		for i, field := range fields {
			if i > 0 {
				out.WriteByte(',')
			}
			if strings.ContainsAny(field, "\",\r\n") {
				out.WriteByte('"')
				out.WriteString(strings.ReplaceAll(field, `"`, `""`))
				out.WriteByte('"')
			} else {
				out.WriteString(field)
			}
		}
		out.WriteString("\r\n")
	}
	return out.String()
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
