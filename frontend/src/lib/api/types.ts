// Kiểu dữ liệu khớp với phản hồi của backend.

/** Vỏ thành công: { "data": ... } */
export type ApiData<T> = { data: T };

/** Vỏ lỗi: { "error": { "code", "message" } } */
export type ApiErrorBody = {
  error: { code: string; message: string };
};

export type Character = {
  id: string;
  slug: string;
  name: string;
  role: string | null;
  bio: string | null;
  image_url: string | null;
  sort_order: number;
  created_at: string;
  updated_at: string;
};

export type Episode = {
  id: string;
  slug: string;
  title: string;
  season: number;
  episode_number: number | null;
  description: string | null;
  video_url: string | null;
  /** ID video YouTube do backend tách từ video_url; null nếu không phải link YouTube. */
  youtube_id: string | null;
  /** Ảnh đại diện: thumbnail_url, hoặc ảnh YouTube, hoặc null. */
  thumbnail: string | null;
  sort_order: number;
  created_at: string;
  updated_at: string;
};
