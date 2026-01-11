// Project status state machine (matches backend ProjectStatus enum)
// P9-038: Added 'configured', 'enriching', 'enriched' statuses for new workflow
export type ProjectStatus =
  | 'created'
  | 'uploading'
  | 'uploaded'
  | 'indexing'
  | 'indexed'
  | 'configured'  // P9-038: After indexed, before enriching
  | 'enriching'
  | 'enriched'
  | 'error'
  | 'deleted'

// Indexing job status (P9-033: added dynamic_nodes stage)
export type IndexingJobStatus =
  | 'queued'
  | 'running'
  | 'parsing'
  | 'dynamic_nodes'
  | 'enriching'
  | 'embedding'
  | 'finalizing'
  | 'completed'
  | 'failed'

export interface Project {
  id: string
  user_id: string
  name: string
  description: string | null
  repo_path: string | null
  status: ProjectStatus
  created_at: string
  updated_at: string
}

export interface IndexingJob {
  id: string
  project_id: string
  status: IndexingJobStatus
  total_files: number | null
  processed_files: number | null
  total_entities: number | null
  processed_entities: number | null
  current_stage: string | null
  error_message: string | null
  started_at: string | null
  completed_at: string | null
  created_at: string
  // Detailed progress fields (from polling)
  current_file?: string | null
  progress_message?: string | null
  progress_percentage?: number | null
}

export interface IndexingProgress {
  job_id: string
  status: IndexingJobStatus
  stage: string
  progress: number
  total_files: number
  processed_files: number
  total_entities: number
  processed_entities: number
  current_file?: string
  message?: string
  estimated_time_remaining?: number
  // P9-034: Entity-level progress
  current_entity?: string
  current_entity_type?: string
  entity_index?: number
  // P9-033: Dynamic node progress
  dynamic_nodes_processed?: number
  dynamic_nodes_total?: number
  current_dynamic_file?: string
}

export interface CostEstimate {
  total_files: number
  total_lines: number
  estimated_entities: number
  estimated_llm_cost: number
  estimated_time_seconds: number
}

// API Request/Response types
export interface CreateProjectRequest {
  name: string
  description?: string
}

export interface UpdateProjectRequest {
  name?: string
  description?: string
}

export interface UploadSourceRequest {
  file: File
}

export interface GitCloneRequest {
  git_url: string
  branch?: string
  auth_token?: string
}

export interface StartIndexingRequest {
  enable_enrichment?: boolean
  enable_embedding?: boolean
  enable_dynamic_nodes?: boolean
  /** Incremental indexing - only process files not yet indexed or that had errors */
  incremental?: boolean
}

export interface ProjectsResponse {
  projects: Project[]
}

export interface ProjectResponse {
  project: Project
  latest_job?: IndexingJob
}

export interface IndexingJobResponse {
  job: IndexingJob
}

export interface CostEstimateResponse {
  estimate: CostEstimate
}

// Index Plan types for file tree preview

/** Information about a Dynamic Node Type that matches a file */
export interface DynamicProcessorMatch {
  id: string
  rule_name: string
  target_node_type: string
}

export interface FileTreeNode {
  name: string
  path: string
  type: 'file' | 'folder'
  language?: string
  processor?: string
  indexable?: boolean
  size_bytes?: number
  /** Dynamic Node Types that match this file (for non-indexable files) */
  dynamic_processors?: DynamicProcessorMatch[]
  children?: FileTreeNode[]
}

export interface LanguageStats {
  files: number
  bytes: number
  processor?: string
}

/** Statistics for Dynamic Node Types */
export interface DynamicNodeStats {
  rule_name: string
  target_node_type: string
  files: number
  bytes: number
}

// by_language can be either new format (LanguageStats) or old format (just count)
export type LanguageStatsValue = LanguageStats | number

export interface IndexPlanStats {
  total_files: number
  indexable_files: number
  non_indexable_files: number
  /** Number of files matching Dynamic Node Types */
  dynamic_node_files?: number
  total_bytes?: number
  total_size_bytes?: number // backward compatibility
  total_size_mb?: number    // backward compatibility
  by_language: Record<string, LanguageStatsValue>
  by_extension?: Record<string, number>
  /** Stats by Dynamic Node Type rule */
  by_dynamic_node_type?: Record<string, DynamicNodeStats>
}

export interface IndexPlan {
  root: FileTreeNode
  stats: IndexPlanStats
}

// Parser type categorization for Index Plan UI
export type ParserType = 'builtin' | 'custom' | 'dynamic' | 'none'

/** Detailed parser information for a file */
export interface ParserInfo {
  type: ParserType
  /** Display name: "TreeSitterPython", "lua-definitions", "ConfigFile" */
  name: string
  details?: {
    /** For custom rules - the rule ID for editing */
    ruleId?: string
    /** For custom rules - the glob pattern */
    filePattern?: string
    /** For custom/dynamic - the rule type (definitions, calls, imports) */
    ruleType?: string
    /** For dynamic - the rule name */
    ruleName?: string
  }
}

/** Stats breakdown by parser type */
export interface ParserTypeStats {
  builtin: number
  custom: number
  dynamic: number
  none: number
}
