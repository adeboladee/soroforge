package main

import (
	"embed"
	"fmt"
	"io/fs"
	"os"
	"path/filepath"
	"strings"
)

//go:embed all:templates
var templateFiles embed.FS

func main() {
	if len(os.Args) < 4 || os.Args[1] != "new" {
		fmt.Println("Usage: soroforge new <project-name> --template <template-name>")
		fmt.Println("Example: soroforge new my-token --template token")
		os.Exit(1)
	}

	projectName := os.Args[2]
	templateFlag := os.Args[3]
	templateName := "token" // default fallback

	if templateFlag == "--template" && len(os.Args) >= 5 {
		templateName = os.Args[4]
	}

	fmt.Printf("🔨 Forging new Soroban project '%s' using template '%s'...\n", projectName, templateName)

	// Locate the embedded template directory
	subFS, err := fs.Sub(templateFiles, filepath.Join("templates", templateName))
	if err != nil {
		fmt.Printf("❌ Error: Template '%s' does not exist.\n", templateName)
		os.Exit(1)
	}

	// Create project root folder
	err = os.Mkdir(projectName, 0755)
	if err != nil && !os.IsExist(err) {
		fmt.Printf("❌ Error creating project directory: %v\n", err)
		os.Exit(1)
	}

	// Walk through and copy embedded template files
	err = fs.WalkDir(subFS, ".", func(path string, d fs.DirEntry, walkErr error) error {
		if walkErr != nil {
			return walkErr
		}

		destPath := filepath.Join(projectName, path)

		if d.IsDir() {
			return os.MkdirAll(destPath, 0755)
		}

		// Read file content from embedded FS
		content, readErr := fs.ReadFile(subFS, path)
		if readErr != nil {
			return readErr
		}

		// If it's Cargo.toml, dynamically inject the project name
		fileContent := string(content)
		if path == "Cargo.toml" {
			fileContent = strings.ReplaceAll(fileContent, "name = \"basic-token\"", fmt.Sprintf("name = \"%s\"", projectName))
		}

		writeErr := os.WriteFile(destPath, []byte(fileContent), 0644)
		if writeErr != nil {
			return writeErr
		}

		fmt.Printf("  ✔ Created %s\n", path)
		return nil
	})

	if err != nil {
		fmt.Printf("❌ Failed to generate project files: %v\n", err)
		os.Exit(1)
	}

	fmt.Println("\n✨ Success! Your Soroban project is forged.")
	fmt.Printf("Run the following commands to get started:\n")
	fmt.Printf("  cd %s\n", projectName)
	fmt.Printf("  cargo test\n")
}