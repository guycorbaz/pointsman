// Closes the list of the documents and the questions about a copy. The listeners are
// on the document, because htmx replaces the content of the page.
const close = (details) => {
  details.open = false;
  details.querySelector("summary").focus();
};

document.addEventListener("click", (event) => {
  const details = event.target.closest("[data-close]")?.closest("details");
  if (details) {
    event.preventDefault();
    close(details);
  }
});

document.addEventListener("keydown", (event) => {
  const details = event.key === "Escape" && event.target.closest("details[data-confirm][open]");
  if (details) {
    close(details);
  }
});

// A question that opens gets the focus. The event does not bubble.
document.addEventListener("toggle", (event) => {
  if (event.target.matches("details[data-confirm][open]")) {
    event.target.querySelector("[data-focus]").focus();
  }
}, true);

// Says which document goes where while the server works.
document.addEventListener("submit", (event) => {
  const text = event.submitter?.dataset.running;
  if (text) {
    document.querySelector("#routing-pending [data-running]").textContent = text;
    document.querySelector("#server-unreachable").hidden = true;
  }
}, true);

document.addEventListener("htmx:error", (event) => {
  if (event.target.matches?.("form")) {
    document.querySelector("#server-unreachable").hidden = false;
  }
});
