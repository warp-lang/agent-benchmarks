package main

import (
	"fmt"
	"io"
	"os"
)

func main() {
	input, _ := io.ReadAll(os.Stdin)
	kind, number := evaluate(string(input))
	if kind == "error" {
		fmt.Printf("error %d\n", number)
		return
	}
	fmt.Println(number)
}

// evaluate returns "value" and the value, or "error" and the offset.
func evaluate(expression string) (string, int64) {
	_ = expression
	return "error", 0
}
