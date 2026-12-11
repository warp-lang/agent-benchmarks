package main

import (
	"bufio"
	"fmt"
	"os"
	"strconv"
	"strings"
)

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

	names := make([]string, 0, n)
	for ; at < len(lines) && len(names) < n; at++ {
		name := strings.TrimSpace(lines[at])
		if name != "" {
			names = append(names, name)
		}
	}

	m := 0
	if at < len(lines) {
		m, _ = strconv.Atoi(strings.TrimSpace(lines[at]))
		at++
	}
	edges := make([][2]string, 0, m)
	for ; at < len(lines) && len(edges) < m; at++ {
		fields := strings.Fields(lines[at])
		if len(fields) < 2 {
			continue
		}
		edges = append(edges, [2]string{fields[0], fields[1]})
	}

	kind, nodes := topological(names, edges)
	fmt.Println(kind)
	if kind == "cycle" {
		fmt.Println(strings.Join(nodes, " "))
		return
	}
	for _, name := range nodes {
		fmt.Println(name)
	}
}

// topological returns "order" and the nodes in order, or "cycle" and the cycle's nodes.
func topological(names []string, edges [][2]string) (string, []string) {
	_, _ = names, edges
	return "none", nil
}
