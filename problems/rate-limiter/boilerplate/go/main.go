package main

import (
	"fmt"
	"io"
	"os"
	"strconv"
	"strings"
)

func main() {
	input, _ := io.ReadAll(os.Stdin)
	fields := strings.Fields(string(input))
	if len(fields) < 4 {
		return
	}
	capacity := number(fields, 0)
	num := number(fields, 1)
	den := number(fields, 2)
	count := int(number(fields, 3))
	timestamps := make([]int64, 0, count)
	for i := 0; i < count; i++ {
		timestamps = append(timestamps, number(fields, 4+i))
	}
	for _, decision := range decide(capacity, num, den, timestamps) {
		fmt.Println(decision)
	}
}

func number(fields []string, index int) int64 {
	if index >= len(fields) {
		return 0
	}
	value, _ := strconv.ParseInt(fields[index], 10, 64)
	return value
}

// decide returns the decision for each request, in order.
func decide(capacity, num, den int64, timestamps []int64) []string {
	_, _, _, _ = capacity, num, den, timestamps
	return []string{"-"}
}
