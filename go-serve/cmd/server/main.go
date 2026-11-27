package main

import (
	"net/http"
	"log"
	"go-serve/internal/config"
	"go-serve/internal/handlers"
)

func main() {
	mux := http.NewServeMux()
	mux.HandleFunc("/serve", handlers.Serve)

	log.Printf("go-serve listening on %s", config.Address)
	log.Fatal(http.ListenAndServe(config.Address, mux))
}