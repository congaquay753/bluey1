import type { ReactNode } from "react";

export function Card({ children, className = "" }: { children: ReactNode; className?: string }) {
  return (
    <div
      className={`overflow-hidden rounded-card border border-border bg-background shadow-sm transition hover:-translate-y-1 hover:shadow-md ${className}`}
    >
      {children}
    </div>
  );
}
