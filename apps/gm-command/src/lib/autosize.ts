/** A text field as tall as its text. */
export function autosize(node: HTMLTextAreaElement, _text?: unknown) {
  const fit = () => { node.style.height = "0"; node.style.height = `${node.scrollHeight + node.offsetHeight - node.clientHeight}px`; };
  const o = typeof ResizeObserver === "undefined" ? null : new ResizeObserver(() => { if (node.clientWidth !== width) { width = node.clientWidth; fit(); } });
  let width = node.clientWidth;
  node.style.overflow = "hidden"; node.style.resize = "none";
  node.addEventListener("input", fit);
  o?.observe(node);
  fit();
  return { update: fit, destroy() { o?.disconnect(); node.removeEventListener("input", fit); } };
}
