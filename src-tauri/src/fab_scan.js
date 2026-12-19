// Evaluated only on the dedicated My Library page. One bounded step per poll.
// Capture the cards before scrolling, including ones that the next render recycles.
(() => {
  if (
    !["https://www.fab.com", "https://fab.com"].includes(location.origin) ||
    location.pathname.replace(/\/+$/, "") !== "/library"
  )
    return null;
  const root = document.querySelector("main, [role=main]") || document.body;
  if (!root) return null;
  const state = (window.__calFabScan ??= {
    seen: new Set(),
    queued: new Set(),
    work: [],
    ready: [],
    active: 0,
    advance: "",
    advancedAt: 0,
    retry: 0,
    first: true,
  });
  const clean = (value) =>
    (value || "").trim().replace(/\s+/g, " ").slice(0, 250);
  const selector = "a[href*='/listings/']";
  const uid = (a) => {
    if (!["https://fab.com", "https://www.fab.com"].includes(a.origin))
      return "";
    return (
      a.pathname
        .match(
          /^\/listings\/([0-9a-f]{8}-(?:[0-9a-f]{4}-){3}[0-9a-f]{12})\/?$/i,
        )?.[1]
        ?.toLowerCase() || ""
    );
  };
  const links = [...root.querySelectorAll(selector)].filter(
    (a) =>
      !a.closest(
        "aside, footer, nav, [hidden], [aria-label*='recommend' i], [aria-label*='you may also like' i]",
      ) &&
      uid(a) &&
      a.getClientRects().length,
  );
  const rows = [];
  let backlog = false;
  for (const link of links) {
    const id = uid(link);
    if (state.seen.has(id) && state.queued.has(id)) continue;
    if (rows.length >= 100) {
      backlog = true;
      break;
    }
    let card = link;
    for (let i = 0; i < 12 && card.parentElement; i++) {
      const p = card.parentElement;
      if (
        p === root ||
        p.matches("main, body, section, ul, ol") ||
        [...p.querySelectorAll(selector)].some(
          (other) => uid(other) && uid(other) !== id,
        )
      )
        break;
      card = p;
      if (
        p.matches("article, li") ||
        (p.querySelector("img") && p.querySelector("a[href*='/sellers/']"))
      )
        break;
    }
    const byline = clean(link.getAttribute("aria-label"));
    const seller =
      clean(card.querySelector("a[href*='/sellers/']")?.textContent) ||
      clean(byline.match(/ by (.+)$/)?.[1]);
    const img = card.querySelector(
      "img[src*='media.fab.com'],img[srcset*='media.fab.com'],img",
    );
    const name =
      clean(link.innerText) ||
      clean(
        card.querySelector("h2,h3,h4,[data-testid='listing-title']")
          ?.textContent,
      ) ||
      (seller && byline.endsWith(" by " + seller)
        ? byline.slice(0, -seller.length - 4)
        : byline) ||
      clean(img?.alt);
    if (!name) continue;
    if (!state.seen.has(id)) {
      rows.push({ id, name, publisher: seller });
      state.seen.add(id);
    }
    if (img && !state.queued.has(id)) {
      const src = img.currentSrc || img.src;
      if (/^https:\/\/media\.fab\.com\//i.test(src)) {
        state.queued.add(id);
        state.work.push({ id, src });
      }
    }
  }
  // Read public art without sending login cookies. A failed cover never blocks a card.
  const pump = () => {
    while (state.active < 4 && state.work.length && state.ready.length < 24) {
      const { id, src } = state.work.shift();
      state.active++;
      const image = new Image();
      image.crossOrigin = "anonymous";
      image.referrerPolicy = "no-referrer";
      const done = () => {
        clearTimeout(timer);
        image.onload = image.onerror = null;
        state.active--;
        pump();
      };
      const timer = setTimeout(done, 9000);
      image.onerror = done;
      image.onload = () => {
        try {
          const canvas = document.createElement("canvas");
          const scale = Math.min(1, 384 / Math.max(image.width, image.height));
          canvas.width = Math.max(1, Math.round(image.width * scale));
          canvas.height = Math.max(1, Math.round(image.height * scale));
          canvas
            .getContext("2d")
            .drawImage(image, 0, 0, canvas.width, canvas.height);
          const jpeg = canvas.toDataURL("image/jpeg", 0.8).split(",")[1];
          if (jpeg && jpeg.length < 160000) state.ready.push({ id, jpeg });
        } catch {
          /* Missing or unsupported artwork is optional. */
        } finally {
          done();
        }
      };
      image.src = src;
    }
  };
  pump();
  const covers = state.ready.splice(0, 12);
  const pending = state.active + state.work.length + state.ready.length;
  let total = null;
  for (const el of root.querySelectorAll(
    "[role=log], [role=status], h1, [aria-setsize]",
  )) {
    const value =
      el.getAttribute("aria-setsize") ||
      el.textContent.match(
        /([\d,]+)\s+(?:results? available|products?\b|assets?\b)/i,
      )?.[1];
    const number = Number(value?.replace(/,/g, ""));
    if (number > 0 && Number.isSafeInteger(number)) {
      total = number;
      break;
    }
  }
  if (!links.length) return { rows, covers, pending, total, empty: true };
  let scroll = document.scrollingElement;
  for (
    let p = links[0].parentElement;
    p && p !== document.body;
    p = p.parentElement
  ) {
    if (
      p.scrollHeight > p.clientHeight + 4 &&
      /auto|scroll/.test(getComputedStyle(p).overflowY)
    ) {
      scroll = p;
      break;
    }
  }
  const bottom =
    scroll.scrollTop + scroll.clientHeight >= scroll.scrollHeight - 4;
  const busy = !!root.querySelector("[aria-busy=true], [role=progressbar]");
  const paused = backlog || pending > 36;
  if (state.first && scroll.scrollTop > 4) {
    scroll.scrollTop = 0;
  } else if (!paused && !bottom) {
    scroll.scrollBy({
      top: Math.max(150, Math.floor(scroll.clientHeight * 0.8)),
      behavior: "instant",
    });
  } else if (bottom && !busy && !pending && !paused) {
    // Only advance controls belonging to the library. Ignore carousel and product actions.
    const next = [...root.querySelectorAll("button, a[rel=next], nav a")].find(
      (el) => {
        if (
          el.closest(
            "article, aside, footer, [aria-roledescription=carousel], [aria-label*='recommend' i]",
          ) ||
          el.matches(":disabled, [aria-disabled=true]") ||
          !el.getClientRects().length
        )
          return false;
        const text = clean(el.getAttribute("aria-label") || el.innerText);
        if (
          !/^(load more( results| products| assets)?|show more (results|products|assets)|next page)$/i.test(
            text,
          ) &&
          !(
            el.matches("a[rel=next]") ||
            (el.closest("nav[aria-label*='pagin' i]") && /^next$/i.test(text))
          )
        )
          return false;
        if (el.tagName === "A")
          return (
            el.origin === location.origin &&
            el.pathname.replace(/\/+$/, "") === "/library"
          );
        return !el.closest("form");
      },
    );
    const last = uid(links[links.length - 1]);
    if (
      next &&
      (state.advance !== last ||
        (Date.now() - state.advancedAt > 4500 && state.retry < 1))
    ) {
      state.retry = state.advance === last ? state.retry + 1 : 0;
      state.advance = last;
      state.advancedAt = Date.now();
      setTimeout(() => {
        if (next.isConnected) next.click();
      }, 80);
    }
  }
  state.first = false;
  return {
    rows,
    covers,
    pending,
    total,
    empty: false,
    bottom: bottom && !paused,
    busy,
    position: scroll.scrollTop,
    height: scroll.scrollHeight,
    last: uid(links[links.length - 1]),
  };
})();
