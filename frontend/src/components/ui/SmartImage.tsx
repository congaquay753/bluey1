"use client";

import Image, { type ImageProps } from "next/image";
import { useState } from "react";

const PLACEHOLDER = "/images/placeholder.svg";

type SmartImageProps = Omit<ImageProps, "src"> & { src: string | null | undefined };

/**
 * Ảnh nhận URL Supabase hoặc đường dẫn /images/...; rỗng hoặc lỗi tải -> ảnh placeholder.
 */
export function SmartImage({ src, alt, ...props }: SmartImageProps) {
  const [failedSrc, setFailedSrc] = useState<string | null>(null);
  const usable = src && src !== failedSrc ? src : PLACEHOLDER;

  return (
    <Image
      {...props}
      src={usable}
      alt={alt}
      // next/image không tối ưu SVG mặc định; SVG phục vụ thẳng.
      unoptimized={usable.endsWith(".svg")}
      onError={() => setFailedSrc(src ?? null)}
    />
  );
}
