import type { ButtonHTMLAttributes } from "react";

export function Button({ className = "", ...props }: ButtonHTMLAttributes<HTMLButtonElement>) {
  return (
    <button
      className={`rounded-full bg-brand-orange px-5 py-2 font-display font-semibold text-white transition hover:brightness-110 ${className}`}
      {...props}
    />
  );
}
