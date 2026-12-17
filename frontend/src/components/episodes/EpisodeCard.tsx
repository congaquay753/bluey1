import Link from "next/link";

import { Card } from "@/components/ui/Card";
import { SmartImage } from "@/components/ui/SmartImage";
import type { Episode } from "@/lib/api/types";

import { episodeCode } from "./format";

export function EpisodeCard({ episode }: { episode: Episode }) {
  return (
    <Link href={`/episodes/${episode.slug}`} className="block">
      <Card>
        <div className="relative aspect-video bg-brand-cream">
          <SmartImage
            src={episode.thumbnail}
            alt=""
            fill
            sizes="(min-width: 1024px) 33vw, (min-width: 640px) 50vw, 100vw"
            className="object-cover"
          />
        </div>
        <div className="space-y-1 p-4">
          <p className="text-sm font-semibold text-brand-blue">{episodeCode(episode)}</p>
          <h3 className="font-display text-xl font-bold">{episode.title}</h3>
        </div>
      </Card>
    </Link>
  );
}
