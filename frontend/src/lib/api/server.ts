// Gọi backend từ Server Component. KHÔNG import file này trong Client Component.
import { connection } from "next/server";

import type { ApiData, ApiErrorBody } from "./types";

export class ApiError extends Error {
  constructor(
    public readonly status: number,
    public readonly code: string,
    message: string,
  ) {
    super(message);
    this.name = "ApiError";
  }
}

function apiBaseUrl(): string {
  const url = process.env.API_URL;
  if (!url) {
    throw new Error("API_URL is not set. Add it to frontend/.env.local (local) or Vercel env.");
  }
  return url.replace(/\/+$/, "");
}

/**
 * GET `${API_URL}/api${path}` và trả về phần `data`.
 * Ném ApiError khi backend trả lỗi (vd: 404 -> code "not_found").
 */
export async function apiGet<T>(path: string): Promise<T> {
  // Render theo từng request (không prerender lúc build) để nội dung sửa trong DB hiện ngay.
  await connection();

  const res = await fetch(`${apiBaseUrl()}/api${path}`, { cache: "no-store" });

  if (!res.ok) {
    // Một số lỗi (vd 503 của health/unavailable_app) không có "error" -> dùng ?.
    const body = (await res.json().catch(() => null)) as Partial<ApiErrorBody> | null;
    throw new ApiError(
      res.status,
      body?.error?.code ?? "unknown",
      body?.error?.message ?? `Request to ${path} failed with status ${res.status}`,
    );
  }

  const body = (await res.json()) as ApiData<T>;
  return body.data;
}
