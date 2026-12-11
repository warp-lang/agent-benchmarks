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
	n, m := len(first), len(second)
	lcs := make([][]int, n+1)
	for i := range lcs {
		lcs[i] = make([]int, m+1)
	}
	for i := n - 1; i >= 0; i-- {
		row, below := lcs[i], lcs[i+1]
		for j := m - 1; j >= 0; j-- {
			if first[i] == second[j] {
				row[j] = below[j+1] + 1
			} else if below[j] >= row[j+1] {
				row[j] = below[j]
			} else {
				row[j] = row[j+1]
			}
		}
	}

	script := make([]operation, 0, n+m)
	i, j := 0, 0
	for i < n && j < m {
		switch {
		case first[i] == second[j]:
			script = append(script, operation{"=", first[i]})
			i++
			j++
		case lcs[i+1][j] == lcs[i][j]:
			script = append(script, operation{"-", first[i]})
			i++
		default:
			script = append(script, operation{"+", second[j]})
			j++
		}
	}
	for ; i < n; i++ {
		script = append(script, operation{"-", first[i]})
	}
	for ; j < m; j++ {
		script = append(script, operation{"+", second[j]})
	}
	return script
}
