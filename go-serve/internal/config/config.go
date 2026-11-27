package config

const (
	// In Go, names beginning with uppercase letters are exported, meaning other packages can access them.
	//- Addr → accessible from other packages.
	// - addr → accessible only within the config package.
	Address = ":8080"
	FilePath = "../data/posts.json"
)