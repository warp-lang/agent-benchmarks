package main

import (
	"bufio"
	"encoding/hex"
	"fmt"
	"os"
	"strings"
)

func main() {
	scanner := bufio.NewScanner(os.Stdin)
	scanner.Buffer(make([]byte, 1<<20), 1<<20)

	lines := make([]string, 0, 4)
	for scanner.Scan() {
		lines = append(lines, scanner.Text())
	}
	if len(lines) == 0 {
		return
	}

	mode := strings.TrimSpace(lines[0])
	text := ""
	if len(lines) > 1 {
		text = strings.TrimSpace(lines[1])
	}
	data, err := hex.DecodeString(text)
	if err != nil {
		return
	}
	if mode == "encode" {
		fmt.Println(hex.EncodeToString(encode(data)))
		return
	}
	fmt.Println(decode(data))
}

// encode returns the frame: the varint length, the payload, and four checksum bytes.
func encode(payload []byte) []byte {
	_ = payload
	return []byte("none")
}

// decode returns the answer line for the frame.
func decode(frame []byte) string {
	_ = frame
	return "none"
}
