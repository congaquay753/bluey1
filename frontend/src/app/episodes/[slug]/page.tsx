import type { Metadata } from "next";
import Link from "next/link";
import { notFound } from "next/navigation";

import { episodeLabel } from "@/components/episodes/format";
import { YouTubeEmbed } from "@/components/episodes/YouTubeEmbed";
import { Container } from "@/components/ui/Container";
import { getEpisode } from "@/lib/api/episodes";
import type { Episode } from "@/lib/api/types";

type Props = PageProps<"/episodes/[slug]">;

export async function generateMetadata({ params }: Props): Promise<Metadata> {
  const episode = await getEpisode((await params).slug);
  // Template trong layout.tsx thêm " | Bluekey".
  return episode ? { title: episode.title } : {};
}

export default async function EpisodePage({ params }: Props) {
  const episode = await getEpisode((await params).slug);
  if (!episode) notFound();

  return (
    <Container className="py-10">
      <article className="mx-auto max-w-4xl space-y-6">
        <Link href="/episodes" className="font-semibold text-brand-blue hover:underline">
          ← All episodes
        </Link>
        <header className="space-y-1">
          <p className="font-semibold text-brand-blue">{episodeLabel(episode)}</p>
          <h1 className="font-display text-3xl font-bold sm:text-4xl">{episode.title}</h1>
        </header>
        <EpisodeVideo episode={episode} />
        {episode.description && <p className="text-lg leading-relaxed">{episode.description}</p>}
      </article>
    </Container>
  );
}

/** YouTube → nhúng; link khác → nút mở tab mới; không có link → "Video coming soon". */
function EpisodeVideo({ episode }: { episode: Episode }) {
  if (episode.youtube_id) {
    return <YouTubeEmbed id={episode.youtube_id} title={episode.title} />;
  }
  if (episode.video_url) {
    return (
      <a
        href={episode.video_url}
        target="_blank"
        rel="noopener noreferrer"
        className="inline-block rounded-full bg-brand-orange px-5 py-2 font-display font-semibold text-white transition hover:brightness-110"
      >
        Watch video ↗
      </a>
    );
  }
  return (
    <div className="flex aspect-video items-center justify-center rounded-card bg-surface font-display text-xl text-muted">
      Video coming soon
    </div>
  );
}
