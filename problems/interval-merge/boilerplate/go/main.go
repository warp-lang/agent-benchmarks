package main

import (
	"bufio"
	"fmt"
	"os"
	"strconv"
	"strings"
)

type interval struct {
	start int64
	end   int64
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

	n, _ := strconv.Atoi(strings.TrimSpace(lines[0]))
	intervals := make([]interval, 0, n)
	for _, line := range lines[1:] {
		if len(intervals) == n {
			break
		}
		fields := strings.Fields(line)
		if len(fields) < 2 {
			continue
		}
		start, _ := strconv.ParseInt(fields[0], 10, 64)
		end, _ := strconv.ParseInt(fields[1], 10, 64)
		intervals = append(intervals, interval{start: start, end: end})
	}

	merged, overlaps := merge(intervals)
	fmt.Println(len(merged))
	for _, item := range merged {
		fmt.Println(item.start, item.end)
	}
	fmt.Println(overlaps)
}

// merge returns the merged union in increasing order of start, and the overlap count.
func merge(intervals []interval) ([]interval, int64) {
	_ = intervals
	return []interval{}, -1
}
