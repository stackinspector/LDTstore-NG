/**
 * Renders a piece of trusted rich text (an HTML fragment) coming from the
 * content data.
 *
 * The content is authored by the site owner only, and the legacy pages already
 * inject it verbatim, so no sanitizing is applied here. If the data source ever
 * becomes untrusted, this is the single place that has to change.
 *
 * TODO(refactor): replace this with the inline-markup renderer once the
 * rich-text link syntax lands (see docs/roadmap.md, "富文本链接语法"). At that
 * point most `<b>`/`<br>`/`<a>` in the content disappear and this component
 * renders structured nodes instead of raw HTML.
 */

export function RichText(props: { html: string; class?: string; block?: boolean }) {
  const html = { __html: props.html };
  return props.block
    ? <div class={props.class} dangerouslySetInnerHTML={html} />
    : <span class={props.class} dangerouslySetInnerHTML={html} />;
}
