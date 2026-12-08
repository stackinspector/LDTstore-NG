/**
 * Renderer for the Markdown subset used by the content: paragraphs, hard line
 * breaks, `**bold**`, `` `code` ``, `[text](url)` and `[label](copy:value)`.
 *
 * The parser is deliberately tiny — the content is authored by one person and
 * the data processor will validate the subset — so no Markdown dependency is
 * pulled into the build.
 */
import type { ComponentChildren } from "preact";

const INLINE = /(\*\*[^*]+\*\*|`[^`]+`|\[[^\]]*\]\([^)]*\))/g;

function renderInline(text: string, interactive: boolean): ComponentChildren[] {
  return text.split(INLINE).filter((part) => part !== "").map((part, index) => {
    if (part.startsWith("**") && part.endsWith("**")) {
      return <strong key={index}>{part.slice(2, -2)}</strong>;
    }
    if (part.startsWith("`") && part.endsWith("`")) {
      return <code key={index}>{part.slice(1, -1)}</code>;
    }
    const link = /^\[([^\]]*)\]\(([^)]*)\)$/.exec(part);
    if (link) {
      const [, label, href] = link;
      if (href.startsWith("copy:")) {
        const value = href.slice("copy:".length);
        // with no JavaScript (plain page) the button degrades to plain text
        return interactive
          ? (
            <button
              type="button"
              class="copy"
              data-copy={value}
              title={`复制 ${value}`}
              key={index}
            >
              {label}
            </button>
          )
          : <span class="copy-static" key={index}>{label}</span>;
      }
      // link labels may themselves contain **bold**
      return (
        <a href={href} target="_blank" rel="noopener" key={index}>
          {renderInline(label, interactive)}
        </a>
      );
    }
    return part;
  });
}

/** Block content: paragraphs separated by blank lines, newlines as `<br>`. */
export function Markdown(props: { md: string; class?: string; interactive?: boolean }) {
  const blocks = props.md.split(/\n{2,}/).filter((block) => block.trim() !== "");
  return (
    <div class={`md${props.class ? ` ${props.class}` : ""}`}>
      {blocks.map((block) => (
        <p>
          {block.split("\n").map((line, index) => (
            <>
              {index > 0 ? <br /> : null}
              {renderInline(line, props.interactive ?? false)}
            </>
          ))}
        </p>
      ))}
    </div>
  );
}

/** Inline content (link labels): no wrapping block element. */
export function MarkdownInline(props: { md: string; interactive?: boolean }) {
  return <>{renderInline(props.md, props.interactive ?? false)}</>;
}
