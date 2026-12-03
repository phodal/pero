export function sectionAnchor(heading: string | undefined, prefix: string): string | undefined {
  const slug = heading?.normalize("NFKC").toLowerCase().replace(/[^\p{Letter}\p{Number}]+/gu, "-").replace(/^-|-$/g, "");
  return slug ? prefix + slug : undefined;
}

export function sectionFragment(id: string): string {
  return "#" + encodeURIComponent(id);
}

export function observeSectionAnchors(page: HTMLElement): () => void {
  function inPage<Kind extends HTMLElement>(selector: string) {
    return Array.from(page.querySelectorAll<Kind>(selector)).filter(element => element.closest(".pero-page") === page);
  }

  function updateAnchors() {
    const used = new Set(inPage("section[data-page-explicit]").map(section => section.id));
    const idsByHeading = new Map<string, string[]>();
    for (const section of inPage("section[data-page-anchor]")) {
      const heading = section.dataset.pageAnchor!;
      const ids = idsByHeading.get(heading) ?? [];
      let ordinal = ids.length + 1;
      let id = ordinal === 1 ? heading : `${heading}-${ordinal}`;
      while (used.has(id)) {
        ordinal++;
        id = `${heading}-${ordinal}`;
      }
      section.id = id;
      used.add(id);
      ids.push(id);
      idsByHeading.set(heading, ids);
    }

    for (const contents of inPage("nav[data-page-contents]")) {
      const matchedLinks = new Map<string, number>();
      for (const link of Array.from(contents.querySelectorAll<HTMLAnchorElement>("a[data-page-link]"))) {
        const heading = link.dataset.pageLink!;
        const index = matchedLinks.get(heading) ?? 0;
        link.setAttribute("href", sectionFragment(idsByHeading.get(heading)?.[index] ?? heading));
        matchedLinks.set(heading, index + 1);
      }
    }
  }

  updateAnchors();
  const observer = new MutationObserver(updateAnchors);
  observer.observe(page, {
    subtree: true, childList: true, attributes: true,
    attributeFilter: ["data-page-anchor", "data-page-explicit", "data-page-link"],
  });
  return () => observer.disconnect();
}
