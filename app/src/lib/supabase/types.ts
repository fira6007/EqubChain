export type Json = string | number | boolean | null | { [key: string]: Json | undefined } | Json[];
export interface Database {
  public: {
    Tables: {
      circles: { Row: Record<string, Json>; Insert: Record<string, Json>; Update: Record<string, Json> };
      members: { Row: Record<string, Json>; Insert: Record<string, Json>; Update: Record<string, Json> };
      rounds: { Row: Record<string, Json>; Insert: Record<string, Json>; Update: Record<string, Json> };
      activity: { Row: Record<string, Json>; Insert: Record<string, Json>; Update: Record<string, Json> };
      invite_links: { Row: Record<string, Json>; Insert: Record<string, Json>; Update: Record<string, Json> };
      notifications: { Row: Record<string, Json>; Insert: Record<string, Json>; Update: Record<string, Json> };
      voice_clips: { Row: Record<string, Json>; Insert: Record<string, Json>; Update: Record<string, Json> };
      profiles: { Row: Record<string, Json>; Insert: Record<string, Json>; Update: Record<string, Json> };
    };
  };
}

