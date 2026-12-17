import type { Episode } from "@/lib/api/types";

type EpisodeNumbering = Pick<Episode, "season" | "episode_number">;

const MAX_SEASON = 2147483647; // giới hạn i32 của backend

/** Giá trị `?season=` hợp lệ (số nguyên dương) → số; còn lại → undefined (= không lọc). */
export function parseSeason(raw: string | string[] | undefined): number | undefined {
  if (typeof raw !== "string" || !/^\d+$/.test(raw)) return undefined;
  const season = Number(raw);
  return season > 0 && season <= MAX_SEASON ? season : undefined;
}

/** "S1 · E2", hoặc "S1" khi chưa có số tập. */
export function episodeCode({ season, episode_number }: EpisodeNumbering): string {
  return episode_number === null ? `S${season}` : `S${season} · E${episode_number}`;
}

/** "Season 1 · Episode 2", hoặc "Season 1" khi chưa có số tập. */
export function episodeLabel({ season, episode_number }: EpisodeNumbering): string {
  return episode_number === null
    ? `Season ${season}`
    : `Season ${season} · Episode ${episode_number}`;
}
