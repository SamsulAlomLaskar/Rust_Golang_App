package storage

import (
	"encoding/json"
	"fmt"
	"os"
	"errors"
)

var (
	ErrNotFound = errors.New("posts file not found")
	ErrInvalidJSON = errors.New("posts file contains invalid JSON")
)

// ReadPosts reads the file and validates that it contains valid JSON.
func ReadPosts(filePath string) ([]byte, error) {
	data, err := os.ReadFile(filePath)

	if err != nil {
			if errors.Is(err, os.ErrNotExist) {
				return nil, ErrNotFound
		}
		return nil, fmt.Errorf("read error %s: %w", filePath, err)
	}

	if !json.Valid(data) {
		return nil, ErrInvalidJSON
	}

	return data, nil
}