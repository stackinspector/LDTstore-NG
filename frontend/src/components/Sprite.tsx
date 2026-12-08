/**
 * The icon set, kept in one place.
 *
 * Paths for `link` / `download` / `search` / `home` / `expand-right` come from the
 * legacy sprite (`fragment/icon.svg.html`) so the graphical page keeps using the
 * same glyphs as before. `settings` is the only new one (the legacy page had no
 * gear).
 *
 * `<Sprite />` is rendered once per page inside `<body>`; everywhere else uses
 * `<Icon name="…" />`, which is a `<use>` reference — the path data appears in
 * the document exactly once.
 */

export type IconName =
  | "link"
  | "download"
  | "search"
  | "home"
  | "settings"
  | "expand-right";

const ICONS: Record<IconName, { box: string; paths: string[] }> = {
  link: {
    box: "0 0 32 32",
    paths: [
      "M13.757 19.868c-0.416 0-0.832-0.159-1.149-0.476-2.973-2.973-2.973-7.81 0-10.783l6-6c1.44-1.44 3.355-2.233 5.392-2.233s3.951 0.793 5.392 2.233c2.973 2.973 2.973 7.81 0 10.783l-2.743 2.743c-0.635 0.635-1.663 0.635-2.298 0s-0.635-1.663 0-2.298l2.743-2.743c1.706-1.706 1.706-4.481 0-6.187-0.826-0.826-1.925-1.281-3.094-1.281s-2.267 0.455-3.094 1.281l-6 6c-1.706 1.706-1.706 4.481 0 6.187 0.635 0.635 0.635 1.663 0 2.298-0.317 0.317-0.733 0.476-1.149 0.476z",
      "M8 31.625c-2.037 0-3.952-0.793-5.392-2.233-2.973-2.973-2.973-7.81 0-10.783l2.743-2.743c0.635-0.635 1.664-0.635 2.298 0s0.635 1.663 0 2.298l-2.743 2.743c-1.706 1.706-1.706 4.481 0 6.187 0.826 0.826 1.925 1.281 3.094 1.281s2.267-0.455 3.094-1.281l6-6c1.706-1.706 1.706-4.481 0-6.187-0.635-0.635-0.635-1.663 0-2.298s1.663-0.635 2.298 0c2.973 2.973 2.973 7.81 0 10.783l-6 6c-1.44 1.44-3.355 2.233-5.392 2.233z",
    ],
  },
  download: {
    box: "0 0 32 32",
    paths: ["M23 14l-8 8-8-8h5v-12h6v12zM15 22h-15v8h30v-8h-15zM28 26h-4v-2h4v2z"],
  },
  search: {
    box: "0 0 32 32",
    paths: [
      "M31.008 27.231l-7.58-6.447c-0.784-0.705-1.622-1.029-2.299-0.998 1.789-2.096 2.87-4.815 2.87-7.787 0-6.627-5.373-12-12-12s-12 5.373-12 12 5.373 12 12 12c2.972 0 5.691-1.081 7.787-2.87-0.031 0.677 0.293 1.515 0.998 2.299l6.447 7.58c1.104 1.226 2.907 1.33 4.007 0.23s0.997-2.903-0.23-4.007zM12 20c-4.418 0-8-3.582-8-8s3.582-8 8-8 8 3.582 8 8-3.582 8-8 8z",
    ],
  },
  home: {
    box: "0 0 32 32",
    paths: [
      "M32 18.451l-16-12.42-16 12.42v-5.064l16-12.42 16 12.42zM28 18v12h-8v-8h-8v8h-8v-12l12-9z",
    ],
  },
  "expand-right": {
    box: "0 0 32 32",
    paths: ["M11.086 22.086l2.829 2.829 8.914-8.914-8.914-8.914-2.828 2.828 6.086 6.086z"],
  },
  settings: {
    box: "0 0 24 24",
    paths: [
      "M19.43 12.98c.04-.32.07-.64.07-.98s-.03-.66-.07-.98l2.11-1.65c.19-.15.24-.42.12-.64l-2-3.46c-.12-.22-.39-.3-.61-.22l-2.49 1c-.52-.4-1.08-.73-1.69-.98l-.38-2.65C14.46 2.18 14.25 2 14 2h-4c-.25 0-.46.18-.49.42l-.38 2.65c-.61.25-1.17.59-1.69.98l-2.49-1c-.23-.09-.49 0-.61.22l-2 3.46c-.13.22-.07.49.12.64l2.11 1.65c-.04.32-.07.65-.07.98s.03.66.07.98l-2.11 1.65c-.19.15-.24.42-.12.64l2 3.46c.12.22.39.3.61.22l2.49-1c.52.4 1.08.73 1.69.98l.38 2.65c.03.24.24.42.49.42h4c.25 0 .46-.18.49-.42l.38-2.65c.61-.25 1.17-.59 1.69-.98l2.49 1c.23.09.49 0 .61-.22l2-3.46c.12-.22.07-.49-.12-.64l-2.11-1.65zM12 15.5A3.5 3.5 0 1 1 12 8.5a3.5 3.5 0 0 1 0 7z",
    ],
  },
};

/** Renders the whole icon set once; every other use is a `<use>` reference. */
export function Sprite() {
  return (
    <svg class="sprite" aria-hidden="true" focusable="false">
      <defs>
        {Object.entries(ICONS).map(([id, icon]) => (
          <symbol id={`icon-${id}`} viewBox={icon.box} key={id}>
            {icon.paths.map((d, index) => <path d={d} key={index} />)}
          </symbol>
        ))}
      </defs>
    </svg>
  );
}

export function Icon(props: { name: IconName; class?: string }) {
  // the base `icon` class carries the 1em sizing; callers only add modifiers
  return (
    <svg class={props.class ? `icon ${props.class}` : "icon"} aria-hidden="true" focusable="false">
      <use href={`#icon-${props.name}`} />
    </svg>
  );
}
