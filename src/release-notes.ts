import { createElement as h, type ReactNode } from "react";

function inline(text: string) {
  return text.split(/(`[^`\n]+`|\*\*[^*\n]+\*\*)/).map((part, key) =>
    key % 2 === 0 ? part : part.startsWith("`")
      ? h("code", { key }, part.slice(1, -1))
      : h("strong", { key }, part.slice(2, -2)));
}

export function ReleaseNotes({ text }: { text: string }) {
  const blocks: ReactNode[] = [];
  const lines = text.trim().split(/\r?\n/);
  for (let i = 0; i < lines.length;) {
    const key = i, line = lines[i++];
    if (!line.trim()) continue;
    const heading = /^(#{1,2}) (.+)/.exec(line);
    if (heading) {
      blocks.push(h(heading[1] === "#" ? "h2" : "h3", { key }, inline(heading[2])));
    } else if (line.startsWith("- ")) {
      const items = [line];
      while (lines[i]?.startsWith("- ")) items.push(lines[i++]);
      blocks.push(h("ul", { key }, items.map((item, index) => h("li", { key: index }, inline(item.slice(2))))));
    } else {
      let paragraph = line;
      while (lines[i]?.trim() && !/^(#{1,2}|-) /.test(lines[i])) paragraph += " " + lines[i++];
      blocks.push(h("p", { key }, inline(paragraph)));
    }
  }
  return blocks;
}
