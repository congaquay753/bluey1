declare const process: {
  env: {
    API_URL?: string;
  };
};

const API_URL = process.env.API_URL || "http://localhost:8080";

export interface CharacterItem {
  id: string;
  name: string;
  role?: string | null;
  bio?: string | null;
  image_url?: string | null;
  created_at?: string;
}

export interface EpisodeItem {
  id: string;
  title: string;
  season: number;
  episode_number?: number | null;
  description?: string | null;
  video_url?: string | null;
  thumbnail_url?: string | null;
  created_at?: string;
}

export interface ActivityItem {
  id: string;
  title: string;
  category?: string | null;
  description?: string | null;
  file_url?: string | null;
  preview_url?: string | null;
  created_at?: string;
}

export interface FavoriteItem {
  id: string;
  user_key: string;
  item_type: string;
  item_id: string;
  created_at?: string;
}

async function fetchJson<T>(path: string): Promise<T> {
  const res = await fetch(`${API_URL}${path}`, {
    cache: "no-store",
  });
  if (!res.ok) {
    throw new Error(`API ${path} failed with status ${res.status}`);
  }
  return res.json() as Promise<T>;
}

export function getCharacters() {
  return fetchJson<CharacterItem[]>("/characters");
}

export function getEpisodes() {
  return fetchJson<EpisodeItem[]>("/episodes");
}

export function getActivities() {
  return fetchJson<ActivityItem[]>("/activities");
}

export function getFavorites() {
  return fetchJson<FavoriteItem[]>("/favorites");
}
