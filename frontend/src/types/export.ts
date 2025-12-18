// Export Analysis types

export interface ExportAnalysisRequest {
  include_features?: boolean
  include_screens?: boolean
  include_batch_jobs?: boolean
  include_api_endpoints?: boolean
  include_database_tables?: boolean
  include_common_functions?: boolean
  include_common_classes?: boolean
  min_usage_count?: number
}

export interface ExportJobResponse {
  job_id: string
  status: string
  message: string
}

export type ExportStatus = 'pending' | 'processing' | 'completed' | 'failed'

export interface ExportJobStatus {
  job_id: string
  status: ExportStatus
  progress: number
  message?: string
  error?: string
  download_url?: string
}
