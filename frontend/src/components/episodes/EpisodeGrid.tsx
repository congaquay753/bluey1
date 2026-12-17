import type { Episode } from "@/lib/api/types";

import { EpisodeCard } from "./EpisodeCard";

export function EpisodeGrid({ episodes, emptyMessage }: { episodes: Episode[]; emptyMessage: string }) {
  if (episodes.length === 0) {
    return <p className="rounded-card bg-surface p-8 text-center text-muted">{emptyMessage}</p>;
  }

  return (
    <ul className="grid gap-4 sm:grid-cols-2 lg:grid-cols-3">
      {episodes.map((episode) => (
        <li key={episode.id}>
          <EpisodeCard episode={episode} />
        </li>
      ))}
    </ul>
  );
}
