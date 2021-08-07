export type RouteStatus =
  | "validated_direct"
  | "validated_pivot"
  | "pivot_degraded"
  | "unvalidated_preview"
  | "unsupported"
  | "abstained_low_confidence";

export type RouteMode = "auto" | "direct_only" | "pivot_only" | "compare_direct_and_pivot";
export type StyleHint = "neutral" | "formal" | "informal" | "technical" | "concise";
export type DomainHint =
  | "general"
  | "conversational"
  | "encyclopedic"
  | "technical"
  | "product_note"
  | "legal_compliance";

export type ExportFormat = "jsonl" | "tmx" | "tsv" | "markdown";

export interface LanguageDescriptor {
  id: string;
  version: number;
  iso639_1: string | null;
  name: string;
  native_name: string;
  family: string;
  script: string;
  trajectory: string;
  enabled_for_training: boolean;
  enabled_for_inference: boolean;
  hub_pivot: string | null;
}

export interface GlossaryRule {
  id: string;
  source_term: string;
  target_term: string;
  source_lang?: string | null;
  target_lang?: string | null;
  case_sensitive: boolean;
  protected_brand: boolean;
  notes?: string | null;
}

export interface GlossaryViolation {
  rule_id: string;
  source_term: string;
  expected_target: string;
  observed_in_target: boolean;
  enforcement_applied: string;
}

export interface PlaceholderRecord {
  token: string;
  kind: string;
  original_surface: string;
  normalized_value: string;
  preserved_in_target: boolean;
}

export interface SegmentSpan {
  start_byte: number;
  end_byte: number;
  text: string;
  kind: string;
  script: string;
}

export interface RoutePath {
  hops: string[];
  mode_used: string;
  is_pivot: boolean;
  pivot_language: string | null;
  status: RouteStatus;
  rationale: string;
}

export interface AlignedSegment {
  index: number;
  source_text: string;
  normalized_source: string;
  target_text: string;
  transliterated_target: string | null;
  source_spans: SegmentSpan[];
  placeholders: PlaceholderRecord[];
  glossary_checks: GlossaryViolation[];
  confidence: number;
  route_used: RoutePath;
}

export interface RevisionEntry {
  revision: number;
  segment_index: number;
  editor: string;
  previous_text: string;
  updated_text: string;
  reason: string | null;
  timestamp: string;
  entry_sha256: string;
}

export interface ProvenanceRecord {
  request_id: string;
  source_sha256: string;
  model_id: string;
  model_sha256: string;
  vocab_sha256: string;
  registry_revision: number;
  created_at: string;
  revisions: RevisionEntry[];
}

export interface TranslationMetrics {
  latency_ms: number;
  source_tokens: number;
  target_tokens: number;
  encoder_steps: number;
  decoder_steps: number;
  peak_arena_bytes: number;
  placeholders_expected: number;
  placeholders_preserved: number;
  glossary_hits: number;
  glossary_satisfied: number;
}

export interface TranslationResult {
  request_id: string;
  detected_source_lang: string;
  source_detection_confidence: number;
  target_lang: string;
  status: RouteStatus;
  confidence: number;
  translation: string;
  transliteration: string | null;
  route: RoutePath;
  pivot_comparison: TranslationResult | null;
  segments: AlignedSegment[];
  warnings: string[];
  metrics: TranslationMetrics;
  provenance: ProvenanceRecord;
}

export interface TranslationRequest {
  text: string;
  source_lang: string | null;
  target_lang: string;
  style: StyleHint;
  domain: DomainHint;
  route_mode: RouteMode;
  transliteration_policy?: string | null;
  glossary: GlossaryRule[];
  protected_brands: string[];
  carryover_context: string[];
}

export interface HealthPayload {
  status: string;
  offline_only: boolean;
  model_id: string;
  model_sha256: string;
  vocab_sha256: string;
  vocab_size: number;
  registry_revision: number;
  tm_entries: number;
}

export interface CapabilitiesPayload {
  languages: LanguageDescriptor[];
  styles: StyleHint[];
  domains: DomainHint[];
  route_modes: RouteMode[];
}

export interface CapabilityCell {
  source: string;
  target: string;
  status: RouteStatus;
  hops: string[];
  train_pairs: number;
  eval_sentences: number;
  bleu: number | null;
  chrf: number | null;
  qe_ece: number | null;
  numeric_preservation: number | null;
  notes: string;
}

export interface CapabilityMatrix {
  schema_version: string;
  generated_at: string;
  model_id: string;
  languages: string[];
  scripts: string[];
  cells: CapabilityCell[];
  summary: Record<string, number>;
}

export interface BatchJobRecord {
  job_id: string;
  status: "queued" | "running" | "paused" | "completed" | "cancelled" | "failed";
  source_lang: string | null;
  target_lang: string;
  total_segments: number;
  completed_segments: number;
  created_at: string;
  updated_at: string;
  result: TranslationResult | null;
  error_message: string | null;
}
