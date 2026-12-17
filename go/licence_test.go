package fluidtwophase

import (
	"bytes"
	"os"
	"path/filepath"
	"testing"
)

var licenceNames = []string{"LICENSE-MIT", "LICENSE-APACHE", "NOTICE"}

// Given the module folder, each license file exists and is not empty.
func TestLicenceFilesPresent(t *testing.T) {
	for _, name := range licenceNames {
		data, err := os.ReadFile(filepath.Clean(name))
		if err != nil {
			t.Errorf("%s: %v", name, err)
			continue
		}
		if len(data) == 0 {
			t.Errorf("%s: empty file", name)
		}
	}
}

// Given a clone, each license copy equals the root file; outside a clone the test skips.
func TestLicenceFilesEqualRoot(t *testing.T) {
	for _, name := range licenceNames {
		t.Run(name, func(t *testing.T) {
			root := repoFile(t, name)
			copied, err := os.ReadFile(filepath.Clean(name))
			if err != nil {
				t.Fatalf("%s: %v", name, err)
			}
			if !bytes.Equal(root, copied) {
				t.Errorf("%s: go/%s differs from the root file", name, name)
			}
		})
	}
}
