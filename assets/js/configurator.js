// Help for the forms of the configurator. Each form works without this file.

const form = document.querySelector("[data-object-form]");

// Letters that Unicode does not split into a plain letter and an accent.
const LETTERS = { æ: "ae", œ: "oe", ß: "ss", ø: "o", đ: "d", ł: "l" };

function idFrom(label) {
  return label
    .toLowerCase()
    .replace(/[æœßøđł]/g, (letter) => LETTERS[letter])
    .normalize("NFKD")
    .replace(/\p{Mark}/gu, "")
    .replace(/[^a-z0-9]+/g, "-")
    .slice(0, 49)
    .replace(/^-+/, "")
    .slice(0, 48)
    .replace(/-+$/, "");
}

/** Proposes the id of a new object from its label, until a person types another one. */
function proposeId() {
  const id = form.querySelector("[data-proposed-id]");
  const label = form.elements.namedItem("label");
  if (!id || !label) {
    return;
  }
  let proposed = idFrom(label.value);
  label.addEventListener("input", () => {
    const isOwn = id.value !== "" && id.value !== proposed;
    proposed = idFrom(label.value);
    if (!isOwn) {
      id.value = proposed;
    }
  });
}

/** Shows where Pointsman looks for the marker of a destination. */
function showMarkerPlace() {
  const place = form.querySelector("[data-marker-place]");
  if (!place) {
    return;
  }
  const { path, marker, marker_in_parent: inParent } = form.elements;
  const update = () => {
    const isKnown = marker.value !== "" && path.value.startsWith("/");
    const folder =
      inParent.value === "true" ? path.value.slice(0, path.value.lastIndexOf("/")) : path.value;
    place.hidden = !isKnown;
    place.querySelector(".mono").textContent = isKnown ? `${folder}/${marker.value}` : "";
  };
  form.addEventListener("input", update);
}

/** Leaves each destination to one step of a route. Without a script, the check of the
 * saved form says so. */
function separateSteps() {
  const steps = [...form.querySelectorAll("[data-step]")];
  const update = () => {
    const used = steps.map((step) => step.value);
    for (const step of steps) {
      for (const option of step.options) {
        option.disabled =
          option.value !== "" && option.value !== step.value && used.includes(option.value);
      }
    }
  };
  form.addEventListener("change", update);
  update();
}

/** Shows only the part of an entry that counts, the route or the queue to open, and sends
 * nothing of the other one. Without a script, both show, and the check of the saved form
 * refuses an entry that fills in both. */
function showChosenPart() {
  const does = form.elements.namedItem("does");
  if (!does) {
    return;
  }
  const parts = {
    route: form.querySelector("[data-step]").closest("fieldset"),
    opens: form.elements.namedItem("opens").closest(".field"),
  };
  const show = (name, isShown) => {
    parts[name].hidden = !isShown;
    for (const control of parts[name].querySelectorAll("select, .step button, [value=add]")) {
      // A button that has no use now is disabled by the page.
      control.dataset.disabled ??= control.disabled;
      control.disabled = !isShown || control.dataset.disabled === "true";
    }
  };
  const update = (mayHideErrors) => {
    for (const [name, part] of Object.entries(parts)) {
      const isChosen = name === does.value;
      show(name, isChosen || (!mayHideErrors && part.querySelector(".note-error") !== null));
    }
  };
  for (const radio of does) {
    radio.addEventListener("change", () => update(true));
  }
  update(false);
}

/** Asks before a person leaves values that are not saved. */
function keepUnsavedValues() {
  let isUnsaved = "unsaved" in form.dataset;
  let isSent = false;
  form.addEventListener("input", () => {
    isUnsaved = true;
  });
  form.addEventListener("submit", () => {
    isSent = true;
  });
  // The page may come back from the history of the browser.
  window.addEventListener("pageshow", () => {
    isSent = false;
  });
  window.addEventListener("beforeunload", (event) => {
    if (isUnsaved && !isSent) {
      event.preventDefault();
    }
  });
}

if (form) {
  proposeId();
  showMarkerPlace();
  separateSteps();
  showChosenPart();
  keepUnsavedValues();
}
