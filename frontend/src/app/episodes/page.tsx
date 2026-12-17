import type { Metadata } from "next";

import { EpisodeGrid } from "@/components/episodes/EpisodeGrid";
import { parseSeason } from "@/components/episodes/format";
import { SeasonFilter } from "@/components/episodes/SeasonFilter";
import { Container } from "@/components/ui/Container";
import { getEpisodes, getSeasons } from "@/lib/api/episodes";

export const metadata: Metadata = { title: "Episodes" };

export default async function EpisodesPage({ searchParams }: PageProps<"/episodes">) {
  const season = parseSeason((await searchParams).season);
  const [seasons, episodes] = await Promise.all([getSeasons(), getEpisodes(season)]);

  return (
    <Container className="space-y-6 py-10">
      <h1 className="font-display text-3xl font-bold sm:text-4xl">Episodes</h1>
      <SeasonFilter seasons={seasons} active={season} />
      <EpisodeGrid
        episodes={episodes}
        emptyMessage={season === undefined ? "No episodes yet." : "No episodes in this season yet."}
      />
    </Container>
  );
}
