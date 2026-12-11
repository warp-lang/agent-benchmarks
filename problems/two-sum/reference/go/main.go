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

	lines := make([]string, 0, 3)
	for scanner.Scan() {
		lines = append(lines, scanner.Text())
	}
	if len(lines) < 3 {
		return
	}

	n, _ := strconv.Atoi(strings.TrimSpace(lines[0]))
	values := make([]int, 0, n)
	for _, field := range strings.Fields(lines[1]) {
		value, _ := strconv.Atoi(field)
		values = append(values, value)
	}
	target, _ := strconv.Atoi(strings.TrimSpace(lines[2]))

	i, j := twoSum(values, target)
	fmt.Println(i, j)
}

// twoSum returns the indices of the two values that add up to target.
func twoSum(values []int, target int) (int, int) {
	seen := make(map[int]int, len(values))
	for i, value := range values {
		if j, ok := seen[target-value]; ok {
			return j, i
		}
		seen[value] = i
	}
	return 0, 0
}
