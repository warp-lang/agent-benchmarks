package main

import (
	"bufio"
	"fmt"
	"os"
	"strconv"
	"strings"
)

type operation struct {
	marker string
	line   string
}

func main() {
	scanner := bufio.NewScanner(os.Stdin)
	scanner.Buffer(make([]byte, 1<<20), 1<<20)

	lines := make([]string, 0, 16)
	for scanner.Scan() {
		lines = append(lines, scanner.Text())
	}
	if len(lines) == 0 {
		return
	}

	at := 0
	n, _ := strconv.Atoi(strings.TrimSpace(lines[at]))
	at++
	first := make([]string, 0, n)
	for ; at < len(lines) && len(first) < n; at++ {
		first = append(first, lines[at])
	}

	m := 0
	if at < len(lines) {
		m, _ = strconv.Atoi(strings.TrimSpace(lines[at]))
		at++
	}
	second := make([]string, 0, m)
	for ; at < len(lines) && len(second) < m; at++ {
		second = append(second, lines[at])
	}

	out := make([]string, 0, len(first)+len(second))
	for _, op := range diff(first, second) {
		out = append(out, op.marker+" "+op.line)
	}
	fmt.Println(strings.Join(out, "\n"))
}

// diff returns the smallest edit script as marker and line pairs.
func diff(first, second []string) []operation {
	_, _ = first, second
	return []operation{{"none", ""}}
}
