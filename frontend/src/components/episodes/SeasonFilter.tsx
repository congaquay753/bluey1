import Link from "next/link";

type FilterItem = { label: string; href: string; season: number | undefined };

/** Hàng link lọc mùa. `active` undefined = đang xem tất cả. */
export function SeasonFilter({ seasons, active }: { seasons: number[]; active: number | undefined }) {
  const items: FilterItem[] = [
    { label: "All", href: "/episodes", season: undefined },
    ...seasons.map((season) => ({
      label: `Season ${season}`,
      href: `/episodes?season=${season}`,
      season,
    })),
  ];

  return (
    <nav aria-label="Filter by season">
      <ul className="flex flex-wrap gap-2">
        {items.map((item) => {
          const isActive = item.season === active;
          return (
            <li key={item.href}>
              <Link
                href={item.href}
                aria-current={isActive ? "page" : undefined}
                className={`inline-block rounded-full border px-4 py-1.5 font-display font-semibold transition ${
                  isActive
                    ? "border-brand-blue bg-brand-blue text-white"
                    : "border-border bg-background hover:border-brand-blue hover:text-brand-blue"
                }`}
              >
                {item.label}
              </Link>
            </li>
          );
        })}
      </ul>
    </nav>
  );
}
