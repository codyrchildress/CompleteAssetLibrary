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
    noSource: new Map(),
    failures: new Map(),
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
  const selector = "a[href*='/listings/'],a[href*='/library/assets/']";
  // Only retrieve card art from known public image hosts, without session cookies.
  const hosts = new Set([
    "media.fab.com",
    "cdn1.epicgames.com",
    "cdn2.unrealengine.com",
    "cdn1.unrealengine.com",
    "cdn2.epicgames.com",
  ]);
  function imageSources(card, id) {
    const candidates = new Set();
    let reason = "without a source image";
    function add(value) {
      if (!value || value.length > 4096) return;
      let url;
      try {
        url = new URL(value, location.href);
      } catch {
        return;
      }
      if (url.protocol !== "https:" || url.port || url.username || url.password)
        return;
      if (!hosts.has(url.hostname)) {
        reason = "from unsupported image hosts";
        return;
      }
      if (/\/(?:avatars?|profile_pictures?|logos?)\//i.test(url.pathname))
        return;
      candidates.add(url.href);
    }
    for (const el of card.querySelectorAll(
      "img, picture source, video[poster]",
    )) {
      if (el.closest("a[href*='/sellers/']")) continue;
      add(el.currentSrc);
      add(el.poster);
      add(el.getAttribute("src"));
      add(el.getAttribute("data-src"));
      for (const entry of (
        el.srcset ||
        el.getAttribute("data-srcset") ||
        ""
      ).split(","))
        add(entry.trim().split(/\s+/)[0]);
    }
    if (!candidates.size) {
      for (const el of card.querySelectorAll("[style*='background']"))
        add(el.style.backgroundImage.match(/url\(["']?([^"')]+)["']?\)/)?.[1]);
    }
    if (!candidates.size) state.noSource.set(id, reason);
    else state.noSource.delete(id);
    return [...candidates].slice(0, 3);
  }
  const uid = (a) => {
    if (!["https://fab.com", "https://www.fab.com"].includes(a.origin))
      return "";
    return (
      a.pathname
        .match(
          /^\/(?:listings|library\/assets)\/([0-9a-f]{8}-(?:[0-9a-f]{4}-){3}[0-9a-f]{12})\/?$/i,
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
    if (state.seen.has(id)) {
      if (state.queued.has(id)) continue;
      // Revisit lazy tiles as they enter the viewport.
      const rect = link.getBoundingClientRect();
      if (
        rect.bottom < -window.innerHeight ||
        rect.top > 2 * window.innerHeight
      )
        continue;
    }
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
      const row = { id, name, publisher: seller };
      if (link.pathname.startsWith("/library/assets/")) row.libraryAsset = true;
      rows.push(row);
      state.seen.add(id);
    }
    if (!state.queued.has(id)) {
      const sources = imageSources(card, id);
      if (sources.length) {
        state.queued.add(id);
        state.work.push({ id, sources, retry: false });
      }
    }
  }
  // Read public art without sending login cookies. A failed cover never blocks a card.
  const pump = () => {
    while (state.active < 4 && state.work.length && state.ready.length < 24) {
      const { id, sources, retry } = state.work.shift();
      const src = sources[0];
      state.active++;
      const image = new Image();
      image.crossOrigin = "anonymous";
      image.referrerPolicy = "no-referrer";
      let saved = false;
      const done = () => {
        clearTimeout(timer);
        image.onload = image.onerror = null;
        if (!saved) {
          if (sources.length > 1)
            state.work.push({ id, sources: sources.slice(1), retry: false });
          else if (!retry) state.work.push({ id, sources, retry: true });
          else state.failures.set(id, "failed to load");
        }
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
          if (
            jpeg &&
            jpeg.length < 160000 &&
            canvas.width >= 4 &&
            canvas.height >= 4
          ) {
            state.ready.push({ id, jpeg });
            saved = true;
          }
        } catch {
          /* Missing or unsupported artwork is optional. */
        } finally {
          done();
        }
      };
      // A normal, non-CORS page load can leave a response without CORS headers
      // in the browser cache. Revalidate public unsigned previews on retry.
      const url = new URL(src);
      if (retry && !url.search) url.searchParams.set("preview", "1");
      image.src = url.href;
    }
  };
  pump();
  const covers = state.ready.splice(0, 12);
  const pending = state.active + state.work.length + state.ready.length;
  const problems = new Map();
  for (const map of [state.noSource, state.failures])
    for (const reason of map.values())
      problems.set(reason, (problems.get(reason) || 0) + 1);
  const artStatus = [...problems]
    .sort((a, b) => b[1] - a[1])
    .slice(0, 3)
    .map(([reason, n]) => n + " " + reason)
    .join(" · ");
  // Fab announces loaded results outside <main>. Its "All products" badge
  // rounds larger numbers, so sum exact top-level categories when available.
  let total = null;
  const number = (text) =>
    /^\d[\d,]*$/.test(text) ? Number(text.replace(/,/g, "")) : 0;
  for (const el of document.querySelectorAll(
    "[role=log], [role=status], [aria-live], main h1",
  )) {
    const text = clean(el.textContent);
    const reported = number(
      text.match(
        /(?:^|\s)([\d,]+)\s+(?:results? available|products?\b|assets?\b)/i,
      )?.[1],
    );
    if (reported) total = Math.max(total || 0, reported);
  }
  const all = [...document.querySelectorAll("[role=treeitem]")].find((el) =>
    /^All products/i.test(clean(el.textContent)),
  );
  if (all) {
    const count = (el) =>
      number(clean(el.textContent).match(/(?:^|[^.\d,])([\d,]+)$/)?.[1]);
    let exact = count(all);
    if (!exact && /[KM]$/i.test(clean(all.textContent))) {
      const siblings = [
        ...(all.closest("[role=tree]") || all.parentElement).querySelectorAll(
          "[role=treeitem]",
        ),
      ].filter(
        (el) => el !== all && !el.parentElement.closest("[role=treeitem]"),
      );
      const counts = siblings.map(count);
      const rounded = clean(all.textContent).match(/([\d.]+)([KM])$/i);
      if (rounded && counts.length > 1 && counts.every(Boolean)) {
        const scale = rounded[2].toUpperCase() === "K" ? 1000 : 1000000;
        const sum = counts.reduce((a, b) => a + b, 0);
        if (Math.abs(sum / scale - Number(rounded[1])) <= 0.051) exact = sum;
      }
    }
    if (exact) total = Math.max(total || 0, exact);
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
    artStatus,
    empty: false,
    bottom: bottom && !paused,
    busy,
    position: scroll.scrollTop,
    height: scroll.scrollHeight,
    last: uid(links[links.length - 1]),
  };
})();
