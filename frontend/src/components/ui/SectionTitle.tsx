import type { ReactNode } from "react";

export function SectionTitle({ children }: { children: ReactNode }) {
  return (
    <h2 className="font-display text-3xl font-bold text-foreground sm:text-4xl">{children}</h2>
  );
}
