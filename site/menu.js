// Remember a language picked by hand, so the root page stops guessing.
document.querySelectorAll("a[hreflang]").forEach(function (a) {
  a.addEventListener("click", function () {
    try { localStorage.setItem("washi-lang", a.getAttribute("hreflang")); } catch (e) {}
  });
});

// Close the language menu on a click outside it or on Escape.
var menu = document.querySelector("details.langs");
if (menu) {
  document.addEventListener("click", function (e) {
    if (menu.open && !menu.contains(e.target)) menu.open = false;
  });
  document.addEventListener("keydown", function (e) {
    if (e.key === "Escape") menu.open = false;
  });
}

// Copy the Homebrew or winget command.
document.querySelectorAll("[data-copy]").forEach(function (b) {
  b.addEventListener("click", function () {
    if (!navigator.clipboard) return;
    navigator.clipboard.writeText(b.dataset.copy).then(function () {
      b.classList.add("copied");
      setTimeout(function () { b.classList.remove("copied"); }, 1400);
    });
  });
});

// Docs: show shortcuts for the Mac or for Windows and Linux; remembered.
var keyButtons = document.querySelectorAll(".keys-switch button");
function showKeys(k) {
  document.documentElement.setAttribute("data-keys", k);
  keyButtons.forEach(function (b) { b.setAttribute("aria-pressed", String(b.dataset.keys === k)); });
}
if (keyButtons.length) {
  showKeys(document.documentElement.getAttribute("data-keys") || "mac");
  keyButtons.forEach(function (b) {
    b.addEventListener("click", function () {
      showKeys(b.dataset.keys);
      try { localStorage.setItem("washi-keys", b.dataset.keys); } catch (e) {}
    });
  });
}
