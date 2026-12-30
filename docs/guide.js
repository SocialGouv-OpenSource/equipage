"use strict";

const get = selector => document.querySelector(selector);
const chapters = [...document.querySelectorAll("article")];
const links = [...document.querySelectorAll("#sidebar nav a")];
const main = get("main");
const toggle = get("#toggle");
const finder = get("#finder");
const field = get("#finder input");
const viewer = get("#viewer");
const scheme = get(".scheme");
const zoom = get("#zoom");
const mobile = matchMedia("(max-width: 960px)");

// Reuse the header artwork for the tab icon.
const icon = document.createElementNS(get(".symbols").namespaceURI, "svg");
icon.setAttribute("viewBox", get("#sail").getAttribute("viewBox"));
icon.setAttribute("color", "#255be6");
icon.innerHTML = get("#sail").innerHTML;
const favicon = document.createElement("link");
favicon.rel = "icon";
favicon.href = "data:image/svg+xml," + encodeURIComponent(new XMLSerializer().serializeToString(icon));
document.head.append(favicon);

function setMenu(open) {
  toggle.setAttribute("aria-expanded", String(open));
  toggle.querySelector("use").setAttribute("href", open ? "#close" : "#menu");
  get("#sidebar").classList.toggle("open", open);
  get("#backdrop").hidden = !open;
  main.inert = open;
}

toggle.onclick = () => {
  const opening = toggle.getAttribute("aria-expanded") !== "true";
  setMenu(opening);
  if (opening) get("[aria-current]").focus();
};
get("#backdrop").onclick = () => { setMenu(false); toggle.focus(); };
function describeViewer() {
  zoom.setAttribute("aria-label", mobile.matches ? "Afficher le schéma seul" : "Agrandir le schéma");
}
describeViewer();
mobile.onchange = () => { setMenu(false); describeViewer(); };

function turn(index, rel) {
  const link = links[index].cloneNode(true);
  link.removeAttribute("aria-current");
  link.rel = rel;
  const arrow = link.querySelector("svg");
  arrow.querySelector("use").setAttribute("href", "#arrow");
  if (rel === "next") link.append(arrow);
  get(".pager").append(link);
}

function showPage(moveFocus = true) {
  setMenu(false);
  for (const dialog of document.querySelectorAll("dialog[open]")) dialog.close();
  const target = document.getElementById(location.hash.slice(1));
  const chapter = target?.closest("article") || chapters[0];
  const index = chapters.indexOf(chapter);
  const title = chapter.querySelector("h1");
  const link = links[index];
  for (const page of chapters) page.hidden = page !== chapter;
  for (const anchor of links) anchor.removeAttribute("aria-current");
  link.setAttribute("aria-current", "page");
  let heading = link.previousElementSibling;
  while (!heading.matches("h2")) heading = heading.previousElementSibling;
  get("#group").textContent = heading.textContent;
  get("#current").textContent = title.textContent;
  document.title = title.textContent + " · Équipage";
  get(".pager").replaceChildren();
  if (index > 0) turn(index - 1, "prev");
  if (index < links.length - 1) turn(index + 1, "next");

  const section = target && target !== chapter && chapter.contains(target) ? target : null;
  if (section?.matches("details")) section.open = true;
  if (moveFocus) {
    const focus = section?.querySelector("summary") || section || title;
    if (!focus.matches("a, summary")) focus.tabIndex = -1;
    focus.focus({ preventScroll: true });
  }
  if (section) section.scrollIntoView({ block: "start" });
  else window.scrollTo(0, 0);
}

window.addEventListener("hashchange", () => showPage());
document.addEventListener("click", event => {
  const link = event.target.closest('a[href^="#"]');
  if (!link || event.ctrlKey || event.metaKey || event.shiftKey || event.altKey) return;
  if (link.classList.contains("skip")) {
    event.preventDefault();
    setMenu(false);
    main.focus();
    window.scrollTo(0, 0);
    return;
  }
  if (link.hash === location.hash) {
    event.preventDefault();
    showPage();
  }
});

const theme = get("#theme");
function renderTheme() {
  const choice = document.documentElement.dataset.theme || "system";
  theme.value = choice;
  const icons = { system: "#monitor", light: "#sun", dark: "#moon" };
  get(".theme use").setAttribute("href", icons[choice]);
}
renderTheme();
theme.onchange = () => {
  const choice = theme.value;
  if (choice === "system") delete document.documentElement.dataset.theme;
  else document.documentElement.dataset.theme = choice;
  renderTheme();
  try {
    if (choice === "system") localStorage.removeItem("equipage-guide-theme");
    else localStorage.setItem("equipage-guide-theme", choice);
  } catch { /* The selection still applies to this page. */ }
};

let copyTimer;
get("#share").onclick = async () => {
  const id = get("article:not([hidden])").id;
  const url = new URL(location.href);
  if (!document.getElementById(url.hash.slice(1))?.closest("article")) url.hash = id;
  try {
    await navigator.clipboard.writeText(url.href);
    get("#share").classList.add("copied");
    get("#share span").textContent = "Lien copié";
    clearTimeout(copyTimer);
    copyTimer = setTimeout(() => {
      get("#share").classList.remove("copied");
      get("#share span").textContent = "Copier le lien";
    }, 1800);
  } catch {
    const input = get("#permalink input");
    input.value = url.href;
    get("#permalink").showModal();
    input.select();
  }
};

// Move the original figure so that SVG references stay unique.
const marker = document.createComment("figure");
zoom.onclick = () => {
  scheme.replaceWith(marker);
  get(".zoom-content").append(scheme);
  viewer.showModal();
};
viewer.onclose = () => {
  marker.replaceWith(scheme);
  zoom.focus({ preventScroll: true });
};

const normalize = text => text.toLowerCase().normalize("NFD")
  .replace(/\p{M}/gu, "").replace(/[’']/g, " ").replace(/\s+/g, " ");
const entries = chapters.map(chapter => {
  const title = chapter.querySelector("h1").textContent;
  const parts = [...chapter.querySelectorAll("p, li, dd, dt, details, .records a, .cards a, h2, h3, .box, .note, .pair > div, figcaption, .node, .figure-tools span")];
  const items = parts.map(part => {
    const walker = document.createTreeWalker(part, NodeFilter.SHOW_TEXT);
    const words = [];
    while (walker.nextNode()) words.push(walker.currentNode.data);
    const text = words.join(" ").trim().replace(/\s+/g, " ").replace(/ ([.,)])/g, "$1").replace(/\( /g, "(");
    return { text, key: normalize(text), target: part.closest("[id]") };
  });
  return { title, chapter, items };
});

function search() {
  const results = get("#results");
  results.replaceChildren();
  const term = normalize(field.value).trim();
  for (const {title, chapter, items} of entries) {
    const hit = items.find(item => item.key.includes(term));
    const inTitle = normalize(title).includes(term);
    if (!hit && !inTitle) continue;
    const link = document.createElement("a");
    link.href = "#" + (inTitle ? chapter.id : hit.target.id);
    link.textContent = title;
    if (term && hit) {
      const excerpt = document.createElement("span");
      const start = Math.max(0, hit.key.indexOf(term) - 48);
      excerpt.textContent = (start ? "…" : "") + hit.text.slice(start, start + 140) +
        (start + 140 < hit.text.length ? "…" : "");
      link.append(excerpt);
    }
    link.onclick = () => finder.close();
    results.append(link);
  }
  const count = results.childElementCount;
  get("#finder [role=status]").textContent = count === 1 ? "Un chapitre trouvé" : count + " chapitres trouvés";
  if (!count) {
    const empty = document.createElement("p");
    empty.textContent = "Aucun chapitre trouvé. Essayez un autre terme.";
    results.append(empty);
  }
}

function openSearch() {
  if (main.inert) toggle.focus();
  setMenu(false);
  finder.showModal();
  field.value = "";
  search();
  field.focus();
}
get(".search").onclick = openSearch;
field.oninput = search;
field.onkeydown = event => {
  if (event.key === "Escape") {
    event.preventDefault();
    finder.close();
  }
  if (event.key === "Enter") {
    event.preventDefault();
    get("#results a")?.click();
  }
};
document.addEventListener("keydown", event => {
  if (get("dialog[open]")) return;
  if ((event.ctrlKey || event.metaKey) && event.key.toLowerCase() === "k") {
    event.preventDefault();
    openSearch();
  }
  if (event.key === "Escape" && main.inert) {
    setMenu(false);
    toggle.focus();
  }
});
for (const dialog of document.querySelectorAll("dialog")) {
  dialog.onclick = event => {
    if (event.target === dialog) dialog.close();
  };
}

document.documentElement.classList.add("js");
showPage(false);
