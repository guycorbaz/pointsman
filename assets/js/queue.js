// Closes the list of the documents. The listener is on the document, because htmx
// replaces the content of the page when an empty queue fills.
document.addEventListener("click", (event) => {
  const details = event.target.closest("[data-close]")?.closest("details");
  if (details) {
    details.open = false;
    details.querySelector("summary").focus();
  }
});
