(function () {
  "use strict";

  var KINDS = ["DEC", "ASM", "FND", "LES", "USE", "HOW", "TOOL", "INV", "DIG"];
  var THEME_KEY = "dossier-theme";

  function make(tag, attributes, text) {
    var element = document.createElement(tag);
    Object.keys(attributes || {}).forEach(function (name) {
      element.setAttribute(name, attributes[name]);
    });
    if (text !== undefined) {
      element.textContent = text;
    }
    return element;
  }

  function cards() {
    return Array.prototype.slice
      .call(document.querySelectorAll('details[id^="e-"]'))
      .filter(function (card) {
        return card.querySelector("summary span.kind") !== null;
      });
  }

  function kindOf(card) {
    var badge = card.querySelector("summary span.kind");
    return badge ? badge.textContent : "";
  }

  function shownTheme() {
    var set = document.documentElement.dataset.theme;
    if (set === "dark" || set === "light") {
      return set;
    }
    var dark =
      typeof window.matchMedia === "function" &&
      window.matchMedia("(prefers-color-scheme: dark)").matches;
    return dark ? "dark" : "light";
  }

  function applyStoredTheme() {
    try {
      var stored = localStorage.getItem(THEME_KEY);
      if (stored === "dark" || stored === "light") {
        document.documentElement.dataset.theme = stored;
      }
    } catch (error) {
      /* a storage that throws changes nothing */
    }
  }

  function switchTheme() {
    var next = shownTheme() === "dark" ? "light" : "dark";
    document.documentElement.dataset.theme = next;
    try {
      localStorage.setItem(THEME_KEY, next);
    } catch (error) {
      /* the choice then lasts until the page is closed */
    }
  }

  function openCardOfHash() {
    var name = window.location.hash.replace(/^#/, "");
    if (name.indexOf("e-") !== 0) {
      return;
    }
    try {
      name = decodeURIComponent(name);
    } catch (error) {
      return;
    }
    var target = document.getElementById(name);
    if (!target || target.tagName.toLowerCase() !== "details") {
      return;
    }
    var around = target;
    while (around) {
      if (around.tagName && around.tagName.toLowerCase() === "details") {
        around.open = true;
      }
      around = around.parentElement;
    }
    target.scrollIntoView();
  }

  function start() {
    var main = document.querySelector("main");
    if (!main) {
      return;
    }
    applyStoredTheme();

    var search = make("input", {
      type: "search",
      placeholder: "Filter entries",
      "aria-label": "Filter entries",
    });
    var kind = make("select", { "aria-label": "Kind" });
    kind.appendChild(make("option", { value: "" }, "All kinds"));
    KINDS.forEach(function (badge) {
      kind.appendChild(make("option", { value: badge }, badge));
    });
    var expand = make("button", { type: "button" }, "Expand all");
    var collapse = make("button", { type: "button" }, "Collapse all");
    var theme = make("button", { type: "button" }, "Light or dark");

    var toolbar = make("div", { class: "toolbar" });
    [search, kind, expand, collapse, theme].forEach(function (control) {
      toolbar.appendChild(control);
    });
    main.insertBefore(toolbar, main.firstChild);

    function filter() {
      var text = search.value.toLowerCase();
      var wanted = kind.value;
      cards().forEach(function (card) {
        var miss = card.textContent.toLowerCase().indexOf(text) === -1;
        var other = wanted !== "" && kindOf(card) !== wanted;
        card.classList.toggle("hidden", miss || other);
      });
      Array.prototype.slice
        .call(document.querySelectorAll("section"))
        .forEach(function (part) {
          var inside = cards().filter(function (card) {
            return part.contains(card);
          });
          var allHidden =
            inside.length > 0 &&
            inside.every(function (card) {
              return card.classList.contains("hidden");
            });
          part.classList.toggle("hidden", allHidden);
        });
    }

    function setOpen(value) {
      cards().forEach(function (card) {
        if (!card.classList.contains("hidden")) {
          card.open = value;
        }
      });
    }

    search.addEventListener("input", filter);
    kind.addEventListener("change", filter);
    expand.addEventListener("click", function () {
      setOpen(true);
    });
    collapse.addEventListener("click", function () {
      setOpen(false);
    });
    theme.addEventListener("click", switchTheme);
    window.addEventListener("hashchange", openCardOfHash);

    openCardOfHash();
  }

  if (document.readyState === "loading") {
    document.addEventListener("DOMContentLoaded", start);
  } else {
    start();
  }
})();
