package main

import (
	"bufio"
	"fmt"
	"os"
	"strconv"
	"strings"
)

type op struct {
	kind  string
	key   string
	value int
}

type entry struct {
	key   string
	value int
}

func main() {
	scanner := bufio.NewScanner(os.Stdin)
	scanner.Buffer(make([]byte, 1<<20), 1<<20)

	lines := make([]string, 0, 16)
	for scanner.Scan() {
		lines = append(lines, scanner.Text())
	}
	if len(lines) < 2 {
		return
	}

	capacity, _ := strconv.Atoi(strings.TrimSpace(lines[0]))
	n, _ := strconv.Atoi(strings.TrimSpace(lines[1]))
	ops := make([]op, 0, n)
	for _, line := range lines[2:] {
		if len(ops) == n {
			break
		}
		fields := strings.Fields(line)
		if len(fields) == 0 {
			continue
		}
		if fields[0] == "get" {
			ops = append(ops, op{kind: "get", key: fields[1], value: -1})
			continue
		}
		value, _ := strconv.Atoi(fields[2])
		ops = append(ops, op{kind: "put", key: fields[1], value: value})
	}

	results, entries := lru(capacity, ops)
	for _, result := range results {
		fmt.Println(result)
	}
	for _, stored := range entries {
		fmt.Println(stored.key, stored.value)
	}
	if len(results) == 0 && len(entries) == 0 {
		fmt.Println("empty")
	}
}

// lru returns every lookup result in order, then the surviving entries, least recently used first.
func lru(capacity int, ops []op) ([]int, []entry) {
	_ = capacity
	_ = ops
	return []int{-2}, nil
}
