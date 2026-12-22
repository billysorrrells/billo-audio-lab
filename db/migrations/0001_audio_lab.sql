-- Billo Audio Lab — core schema (inside BILLO, never a new project)
create schema if not exists audio_lab;

create table if not exists audio_lab.sources (
  source_id uuid primary key default gen_random_uuid(),
  title text not null,
  authors text,
  edition text,
  publication_date text,
  verified_at timestamptz,
  doi_or_isbn text,
  url text,
  rights_id text,
  source_type text,
  version text default '0.1.0',
  content_hash text,
  metadata jsonb default '{}'::jsonb,
  created_at timestamptz default now()
);

create table if not exists audio_lab.claims (
  claim_id uuid primary key default gen_random_uuid(),
  source_id uuid references audio_lab.sources(source_id) on delete set null,
  source_version text,
  locator text,
  statement text not null,
  claim_type text,
  evidence_strength text,
  review_status text default 'unreviewed',
  scope text,
  contradicts_claim_ids uuid[] default '{}',
  created_at timestamptz default now()
);

create table if not exists audio_lab.concepts (
  concept_id text primary key,
  label text not null,
  definition text,
  equations jsonb default '[]'::jsonb,
  why text,
  hear text,
  measure text,
  fix text,
  failure_modes jsonb default '[]'::jsonb,
  source_refs jsonb default '[]'::jsonb,
  version text default '0.1.0',
  created_at timestamptz default now()
);

create table if not exists audio_lab.assets (
  asset_id uuid primary key default gen_random_uuid(),
  project_id text default 'billo-audio-lab',
  rights_id text,
  storage_ref text,
  sha256 text unique,
  session_id text,
  artist_group_id text,
  sample_rate_hz int,
  channels int,
  duration_seconds numeric,
  format text,
  parent_asset_ids uuid[] default '{}',
  dataset_split text,
  created_at timestamptz default now()
);

create table if not exists audio_lab.measurements (
  measurement_id uuid primary key default gen_random_uuid(),
  asset_id uuid references audio_lab.assets(asset_id) on delete cascade,
  algorithm_id text not null,
  algorithm_version text not null,
  parameters jsonb default '{}'::jsonb,
  window_start_ms numeric,
  window_end_ms numeric,
  metric text,
  value numeric,
  unit text,
  uncertainty numeric,
  analysis_run_id uuid,
  created_at timestamptz default now()
);

create table if not exists audio_lab.chains (
  chain_id uuid primary key default gen_random_uuid(),
  version text not null,
  graph jsonb not null,
  parameter_units jsonb default '{}'::jsonb,
  target_role text,
  latency_samples int,
  source_claim_ids uuid[] default '{}',
  author_id text,
  created_at timestamptz default now()
);

create table if not exists audio_lab.experiments (
  experiment_id uuid primary key default gen_random_uuid(),
  hypothesis text,
  input_asset_ids uuid[] default '{}',
  chain_versions text[] default '{}',
  render_asset_ids uuid[] default '{}',
  metrics jsonb default '{}'::jsonb,
  blind_test_id text,
  method text,
  result text,
  limitations text,
  reproduction_command text,
  created_at timestamptz default now()
);

create table if not exists audio_lab.runs (
  run_id uuid primary key default gen_random_uuid(),
  work_package_id text,
  agent_role text,
  model_version text,
  parent_run_id uuid,
  input_manifest_hash text,
  started_at timestamptz,
  finished_at timestamptz,
  status text default 'not_started',
  artifact_ids uuid[] default '{}',
  test_ids text[] default '{}',
  reviewer_id text,
  limitations text,
  created_at timestamptz default now()
);

create table if not exists audio_lab.artifacts (
  artifact_id uuid primary key default gen_random_uuid(),
  project_id text default 'billo-audio-lab',
  uri text,
  sha256 text,
  media_type text,
  version text,
  producer_run_id uuid,
  access_scope text default 'private',
  created_at timestamptz default now()
);

create table if not exists audio_lab.decisions (
  decision_id uuid primary key default gen_random_uuid(),
  context text,
  alternatives jsonb default '[]'::jsonb,
  chosen_option text,
  rationale text,
  evidence_ids text[] default '{}',
  approval_status text default 'proposed',
  supersedes_id uuid,
  created_at timestamptz default now()
);
