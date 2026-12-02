/**
 * Pure layout math for the tile board.
 *
 * The model follows the design slide: the board is a sequence of columns, each
 * column is {@link COLUMNS} standard tiles wide, groups stack vertically inside a
 * column, and a group is never split across two columns. A column holds up to
 * {@link COLUMN_ROWS} rows; the next group that does not fit starts a new column.
 *
 * Computed here (rather than with CSS grid) so the packing is deterministic and
 * identical in the prerender and in the hydrated island.
 */
import type { BoardGroup, Tile, TileSize } from "../types.ts";

/** A column is four standard tiles wide. */
export const COLUMNS = 4;

/** Rows per column, from the design slide. */
export const COLUMN_ROWS = 4;

/** Tile footprint in column units. */
const SIZE: Record<TileSize, { w: number; h: number }> = {
  small: { w: 1, h: 1 },
  wide: { w: 2, h: 1 },
  large: { w: 2, h: 2 },
};

export interface Cell {
  tile: Tile;
  x: number;
  y: number;
  w: number;
  h: number;
}

export interface PlacedGroup {
  title?: string;
  cells: Cell[];
  rows: number;
}

export interface BoardColumn {
  groups: PlacedGroup[];
  rows: number;
}

/** First-fit packing of one group into a column of `width` units. */
export function packGroup(
  title: string | undefined,
  tiles: Tile[],
  width: number = COLUMNS,
): PlacedGroup {
  const grid: boolean[][] = [];
  const cells: Cell[] = [];

  const free = (x: number, y: number, w: number, h: number): boolean => {
    for (let dy = 0; dy < h; dy++) {
      for (let dx = 0; dx < w; dx++) {
        if (grid[y + dy]?.[x + dx]) return false;
      }
    }
    return true;
  };

  for (const tile of tiles) {
    const size = SIZE[tile.size] ?? SIZE.small;
    const w = Math.min(size.w, width);
    let placed = false;

    for (let y = 0; !placed; y++) {
      for (let x = 0; x + w <= width; x++) {
        if (!free(x, y, w, size.h)) continue;
        for (let dy = 0; dy < size.h; dy++) {
          grid[y + dy] ??= [];
          for (let dx = 0; dx < w; dx++) grid[y + dy][x + dx] = true;
        }
        cells.push({ tile, x, y, w, h: size.h });
        placed = true;
        break;
      }
    }
  }

  return { title, cells, rows: Math.max(grid.length, 1) };
}

/** Stack groups into columns of at most `capacity` rows. */
export function layoutBoard(
  groups: BoardGroup[],
  width: number = COLUMNS,
  capacity: number = COLUMN_ROWS,
): BoardColumn[] {
  const columns: BoardColumn[] = [];

  for (const group of groups) {
    const placed = packGroup(group.title, group.tiles, width);
    let column = columns[columns.length - 1];
    if (!column || (column.groups.length > 0 && column.rows + placed.rows > capacity)) {
      column = { groups: [], rows: 0 };
      columns.push(column);
    }
    column.groups.push(placed);
    column.rows += placed.rows;
  }

  return columns;
}

/** Stable hue per name, so a tile keeps its colour between builds. */
export function hue(name: string): number {
  let hash = 0;
  for (const char of name) hash = (hash * 31 + char.codePointAt(0)!) % 1_000_003;
  // golden angle, so neighbouring names do not end up with neighbouring hues
  return Math.round((hash * 137.508) % 360);
}
