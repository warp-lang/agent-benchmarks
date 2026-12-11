package main

import (
	"bufio"
	"fmt"
	"os"
	"sort"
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
	sorted := make([]interval, len(intervals))
	copy(sorted, intervals)
	sort.Slice(sorted, func(i, j int) bool {
		if sorted[i].start != sorted[j].start {
			return sorted[i].start < sorted[j].start
		}
		return sorted[i].end < sorted[j].end
	})

	merged := make([]interval, 0, len(sorted))
	for _, current := range sorted {
		if current.start == current.end {
			continue
		}
		last := len(merged) - 1
		if last >= 0 && current.start <= merged[last].end {
			if current.end > merged[last].end {
				merged[last].end = current.end
			}
			continue
		}
		merged = append(merged, current)
	}

	var overlaps int64
	for i := range intervals {
		for j := i + 1; j < len(intervals); j++ {
			if max(intervals[i].start, intervals[j].start) < min(intervals[i].end, intervals[j].end) {
				overlaps++
			}
		}
	}
	return merged, overlaps
}
