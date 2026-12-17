import { cache } from "react";

import { ApiError, apiGet } from "./server";
import type { Episode } from "./types";

export function getEpisodes(season?: number): Promise<Episode[]> {
  const query = season === undefined ? "" : `?season=${season}`;
  return apiGet<Episode[]>(`/episodes${query}`);
}

export function getSeasons(): Promise<number[]> {
  return apiGet<number[]>("/episodes/seasons");
}

/**
 * Tập theo slug, hoặc null nếu không có (404). Lỗi khác vẫn ném ra để error.tsx xử lý.
 * `cache` gộp lời gọi trùng trong cùng một request (generateMetadata và page).
 */
export const getEpisode = cache(async (slug: string): Promise<Episode | null> => {
  try {
    return await apiGet<Episode>(`/episodes/${encodeURIComponent(slug)}`);
  } catch (error) {
    if (error instanceof ApiError && error.code === "not_found") return null;
    throw error;
  }
});
