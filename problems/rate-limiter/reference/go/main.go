package main

import (
	"fmt"
	"io"
	"os"
	"strconv"
	"strings"
)

// decide returns the decision for each request, in order.
//
// The bucket's credit is carried as a whole number of 1/den token units, which
// keeps every step exact: full is the bucket's capacity in those units, and a
// request costs den of them.
func decide(capacity, num, den int64, timestamps []int64) []string {
	full := capacity * den
	credit := full
	now := int64(0)
	decisions := make([]string, 0, len(timestamps))
	for _, stamp := range timestamps {
		if stamp > now {
			credit += (stamp - now) * num
			if credit > full {
				credit = full
			}
			now = stamp
		}
		if credit >= den {
			credit -= den
			decisions = append(decisions, "allowed")
		} else {
			decisions = append(decisions, "denied")
		}
	}
	return decisions
}

func number(fields []string, index int) int64 {
	if index >= len(fields) {
		return 0
	}
	value, _ := strconv.ParseInt(fields[index], 10, 64)
	return value
}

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
