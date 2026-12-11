package main

import (
	"bufio"
	"container/heap"
	"fmt"
	"os"
	"sort"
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
	sorted := append([]string(nil), names...)
	sort.Strings(sorted)

	index := make(map[string]int, len(sorted))
	for i, name := range sorted {
		index[name] = i
	}

	adj := make([][]int, len(sorted))
	indegree := make([]int, len(sorted))
	seen := make(map[[2]int]bool, len(edges))
	for _, edge := range edges {
		pair := [2]int{index[edge[0]], index[edge[1]]}
		if seen[pair] {
			continue
		}
		seen[pair] = true
		adj[pair[0]] = append(adj[pair[0]], pair[1])
		indegree[pair[1]]++
	}
	for i := range adj {
		sort.Ints(adj[i])
	}

	ready := &nodeHeap{}
	heap.Init(ready)
	for node, degree := range indegree {
		if degree == 0 {
			heap.Push(ready, node)
		}
	}
	order := make([]string, 0, len(sorted))
	for ready.Len() > 0 {
		node := heap.Pop(ready).(int)
		order = append(order, sorted[node])
		for _, target := range adj[node] {
			indegree[target]--
			if indegree[target] == 0 {
				heap.Push(ready, target)
			}
		}
	}
	if len(order) == len(sorted) {
		return "order", order
	}

	const (
		unvisited = 0
		onPath    = 1
		finished  = 2
	)
	state := make([]int, len(sorted))
	position := make([]int, len(sorted))
	path := make([]int, 0, len(sorted))
	type frame struct{ node, next int }
	stack := make([]frame, 0, len(sorted))
	for root := range sorted {
		if state[root] != unvisited {
			continue
		}
		state[root] = onPath
		position[root] = len(path)
		path = append(path, root)
		stack = append(stack, frame{root, 0})
		for len(stack) > 0 {
			top := len(stack) - 1
			node := stack[top].node
			if stack[top].next < len(adj[node]) {
				target := adj[node][stack[top].next]
				stack[top].next++
				if state[target] == onPath {
					cycle := make([]string, 0, len(path)-position[target])
					for _, on := range path[position[target]:] {
						cycle = append(cycle, sorted[on])
					}
					return "cycle", cycle
				}
				if state[target] == unvisited {
					state[target] = onPath
					position[target] = len(path)
					path = append(path, target)
					stack = append(stack, frame{target, 0})
				}
				continue
			}
			state[node] = finished
			path = path[:len(path)-1]
			stack = stack[:len(stack)-1]
		}
	}
	return "order", order
}

// nodeHeap keeps node indices, which are already in increasing order of name.
type nodeHeap []int

func (h nodeHeap) Len() int            { return len(h) }
func (h nodeHeap) Less(i, j int) bool  { return h[i] < h[j] }
func (h nodeHeap) Swap(i, j int)       { h[i], h[j] = h[j], h[i] }
func (h *nodeHeap) Push(x interface{}) { *h = append(*h, x.(int)) }
func (h *nodeHeap) Pop() interface{} {
	old := *h
	last := len(old) - 1
	value := old[last]
	*h = old[:last]
	return value
}
