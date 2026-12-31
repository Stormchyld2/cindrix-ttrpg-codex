/** Prints one document through the system's own dialog, which can also save a PDF. Works offline and opens no window. */
export function printSheet(title: string, html: string): void {
  document.getElementById("print-sheet")?.remove();
  const sheet = document.createElement("div");
  sheet.id = "print-sheet";
  // Only ever given editor HTML that the project service rebuilt from its short list of elements.
  sheet.innerHTML = html;
  const style = document.createElement("style");
  style.textContent = `#print-sheet { display: none; }
@media print {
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
