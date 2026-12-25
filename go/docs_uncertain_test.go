package fluidtwophase

import (
	"strings"
	"testing"
)

func TestDocsGoUncertaintySection(t *testing.T) {
	doc := string(repoFile(t, "docs/go.md"))
	head, section, found := strings.Cut(doc, "## Uncertainty")
	if !found {
		t.Fatal("docs/go.md: missing Uncertainty section")
	}
	if strings.Contains(strings.ToLower(head), "uncertain") {
		t.Error("docs/go.md: text before the Uncertainty section mentions uncertainty")
	}
	if !strings.Contains(section, "Plain calls do not change") || !strings.Contains(section, "FrictionGradientU") {
		t.Error("docs/go.md: Uncertainty section lacks the plain/U pair or the unchanged statement")
	}
	src := readGoDocFile(t, "example_uncertain_test.go")
	body := strings.SplitN(strings.SplitN(src, "\t// docs-u:start\n", 2)[1], "\n\t// docs-u:end", 2)[0]
	code := strings.TrimPrefix(strings.ReplaceAll(body, "\n\t", "\n"), "\t")
	if !strings.Contains(section, "```go\n"+code+"\n```") {
		t.Error("docs/go.md: uncertainty example differs from example_uncertain_test.go")
	}
}
