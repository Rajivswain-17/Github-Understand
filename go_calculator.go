package main

import (
	"bufio"
	"errors"
	"fmt"
	"math"
	"os"
	"strconv"
	"strings"
)

func calculate(a float64, op string, b float64) (float64, error) {
	switch op {
	case "+":
		return a + b, nil
	case "-":
		return a - b, nil
	case "*":
		return a * b, nil
	case "/":
		if b == 0 {
			return 0, errors.New("cannot divide by zero")
		}
		return a / b, nil
	case "**":
		return math.Pow(a, b), nil
	default:
		return 0, fmt.Errorf("unknown operator %q", op)
	}
}

func main() {
	fmt.Println("Enter an expression like 2 + 3. Operators: + - * / **. Type quit to exit.")
	input := bufio.NewScanner(os.Stdin)
	for {
		fmt.Print("> ")
		if !input.Scan() {
			break
		}
		line := strings.TrimSpace(input.Text())
		if line == "quit" || line == "exit" {
			return
		}
		if line == "" {
			continue
		}
		parts := strings.Fields(line)
		if len(parts) != 3 {
			fmt.Println("Use spaces around the operator, like 2 + 3.")
			continue
		}
		a, errA := strconv.ParseFloat(parts[0], 64)
		b, errB := strconv.ParseFloat(parts[2], 64)
		if errA != nil || errB != nil {
			fmt.Println("Enter a number on each side of the operator.")
			continue
		}
		result, err := calculate(a, parts[1], b)
		if err != nil {
			fmt.Println("Error:", err)
			continue
		}
		fmt.Println(result)
	}
	if err := input.Err(); err != nil {
		fmt.Fprintln(os.Stderr, err)
	}
}
