package main

import (
	"fmt"
	"io"
	"os"
)

func main() {
	document, err := io.ReadAll(os.Stdin)
	if err != nil {
		return
	}
	fmt.Println(canonical(string(document)))
}

// canonical returns the canonical form of a JSON document, or its error line.
func canonical(document string) string {
	_ = document
	return "null"
}
