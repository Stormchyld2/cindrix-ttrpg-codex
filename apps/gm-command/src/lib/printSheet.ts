/** Prints one document through the system's own dialog, which can also save a PDF. Works offline and opens no window. */
export function printSheet(title: string, html: string): void {
  document.getElementById("print-sheet")?.remove();
  const sheet = document.createElement("div");
  sheet.id = "print-sheet";
  // Only ever given HTML that the project service built from its short list of elements.
  sheet.innerHTML = html;
  const style = document.createElement("style");
  style.textContent = `#print-sheet { display: none; }
@media print {
  #print-sheet img { max-width: 100%; } #print-sheet table { width: 100%; border-collapse: collapse; } #print-sheet th, #print-sheet td { padding: 3px 6px; border: 1px solid #999; text-align: left; vertical-align: top; } #print-sheet tr { break-inside: avoid; }
  html, body { height: auto !important; overflow: visible !important; background: #fff !important; }
  body > *:not(#print-sheet) { display: none !important; }
  #print-sheet { display: block; color: #000; font: 12pt/1.6 Georgia, serif; }
  #print-sheet section { break-before: page; } #print-sheet section:first-child { break-before: auto; }
  #print-sheet h1 { margin: 20% 0 2em; font-size: 20pt; text-align: center; } #print-sheet h2, #print-sheet h3 { break-after: avoid; }
  #print-sheet p { margin: 0; white-space: pre-wrap; orphans: 2; widows: 2; } #print-sheet p + p { text-indent: 1.5em; }
  #print-sheet blockquote { margin: 1em 2em; } #print-sheet hr { margin: 1em 0; border: 0; text-align: center; } #print-sheet hr::before { content: "* * *"; }
}`;
  sheet.prepend(style);
  document.body.append(sheet);
  const old = document.title;
  document.title = title;
  addEventListener("afterprint", () => { sheet.remove(); document.title = old; }, { once: true });
  window.print();
}
