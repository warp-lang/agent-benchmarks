package main

import (
	"fmt"
	"io"
	"os"
	"strings"
)

func main() {
	data, err := io.ReadAll(os.Stdin)
	if err != nil {
		return
	}
	text := string(data)
	cut := strings.IndexByte(text, '\n')
	if cut < 0 {
		fmt.Println(matches(text, ""))
		return
	}
	pattern := text[:cut]
	subject := strings.TrimSuffix(text[cut+1:], "\n")
	fmt.Println(matches(pattern, subject))
}

// matches returns "match" or "no match".
func matches(pattern, subject string) string {
	_, _ = pattern, subject
	return "none"
}
