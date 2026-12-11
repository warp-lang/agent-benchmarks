package main

import (
	"bufio"
	"container/list"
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
	order := list.New()
	index := make(map[string]*list.Element, capacity)
	results := make([]int, 0, len(ops))

	for _, operation := range ops {
		if operation.kind == "get" {
			element, ok := index[operation.key]
			if !ok {
				results = append(results, -1)
				continue
			}
			order.MoveToFront(element)
			results = append(results, element.Value.(*entry).value)
			continue
		}
		if capacity == 0 {
			continue
		}
		if element, ok := index[operation.key]; ok {
			element.Value.(*entry).value = operation.value
			order.MoveToFront(element)
			continue
		}
		index[operation.key] = order.PushFront(&entry{key: operation.key, value: operation.value})
		if order.Len() > capacity {
			oldest := order.Back()
			order.Remove(oldest)
			delete(index, oldest.Value.(*entry).key)
		}
	}

	entries := make([]entry, 0, order.Len())
	for element := order.Back(); element != nil; element = element.Prev() {
		entries = append(entries, *element.Value.(*entry))
	}
	return results, entries
}
