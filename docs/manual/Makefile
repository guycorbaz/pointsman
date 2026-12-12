MAIN := pointsman-manual

.PHONY: pdf check clean

pdf:
	latexmk $(MAIN).tex

# Fails while any section is still a placeholder; run before a release.
check:
	@! grep -rn 'begin{placeholder}' chapters/ || { echo "Placeholders remain."; exit 1; }

clean:
	latexmk -C $(MAIN).tex
	rm -rf build
