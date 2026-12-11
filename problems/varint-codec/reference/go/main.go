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
	out := make([]byte, 0, len(payload)+9)
	value := uint32(len(payload))
	for {
		group := byte(value & 0x7F)
		value >>= 7
		if value != 0 {
			out = append(out, group|0x80)
		} else {
			out = append(out, group)
			break
		}
	}
	out = append(out, payload...)
	check := checksum(payload)
	out = append(out, byte(check>>24), byte(check>>16), byte(check>>8), byte(check))
	return out
}

func checksum(payload []byte) uint32 {
	value := uint32(2166136261)
	for _, b := range payload {
		value = (value ^ uint32(b)) * 16777619
	}
	return value
}

// decode returns the answer line for the frame.
func decode(frame []byte) string {
	total := len(frame)
	var value uint32
	at := 0
	for {
		if at == total {
			return fmt.Sprintf("error truncated-varint %d", total)
		}
		current := frame[at]
		if at == 4 {
			low := current & 0x7F
			if current&0x80 != 0 || low > 0x0F || low == 0 {
				return "error overlong-varint 4"
			}
			value |= uint32(low) << 28
			at++
			break
		}
		value |= uint32(current&0x7F) << (7 * uint(at))
		at++
		if current&0x80 == 0 {
			if current == 0 && at > 1 {
				return fmt.Sprintf("error overlong-varint %d", at-1)
			}
			break
		}
	}

	length := uint64(value)
	if length > uint64(total-at) {
		return fmt.Sprintf("error truncated-payload %d", total)
	}
	payload := frame[at : at+int(length)]
	at += int(length)
	if total-at < 4 {
		return fmt.Sprintf("error truncated-checksum %d", total)
	}
	check := checksum(payload)
	expected := [4]byte{byte(check >> 24), byte(check >> 16), byte(check >> 8), byte(check)}
	for k := 0; k < 4; k++ {
		if frame[at+k] != expected[k] {
			return fmt.Sprintf("error checksum-mismatch %d", at+k)
		}
	}
	at += 4
	if at != total {
		return fmt.Sprintf("error trailing-bytes %d", at)
	}
	if length == 0 {
		return "ok 0"
	}
	return fmt.Sprintf("ok %d %s", length, hex.EncodeToString(payload))
}
