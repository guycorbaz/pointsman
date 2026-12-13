MAIN := pointsman-manual

.PHONY: pdf check clean

pdf:
	latexmk $(MAIN).tex

# Measures the rules of writing-guide.md; needs Python 3 only. CI runs it.
check:
	@python3 -I check.py

clean:
	latexmk -C $(MAIN).tex
	rm -rf build
