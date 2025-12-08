// P7-032: System Prompt types

export type PromptCreationMethod = 'Template' | 'LLMGenerated' | 'Manual' | 'Hybrid'

export interface SystemPrompt {
  id: string
  project_id: string
  version: string
  content: string
  creation_method: PromptCreationMethod
  template_id?: string
  generated_by_model?: string
  last_edited_by?: string
  codebase_hash?: string
  is_active: boolean
  is_stale: boolean
  created_at: string
  updated_at: string
}

export interface CreateSystemPromptRequest {
  content: string
  creation_method?: PromptCreationMethod
  template_id?: string
}

export interface UpdateSystemPromptRequest {
  content: string
}

export interface SystemPromptTemplate {
  id: string
  name: string
  description: string
  template_content: string
  category: string
  variables: string[]
  is_system: boolean
  display_order: number
}

export interface SystemPromptTemplateInfo {
  id: string
  name: string
  description: string
  category: string
  variables: string[]
}

export interface CreateFromTemplateRequest {
  template_id: string
  variables: Record<string, unknown>
}

export interface SystemPromptVersionInfo {
  id: string
  version: string
  creation_method: string
  is_active: boolean
  created_at: string
  updated_at: string
}

// LLM Generation types (P5-023)
export interface GeneratePromptRequest {
  template_id?: string
  additional_context?: string
  include_file_structure?: boolean
  include_dependencies?: boolean
  focus_areas?: string[]
}

export interface GeneratedPromptResponse {
  content: string
  model_used: string
  analysis_summary: {
    total_files: number
    languages: string[]
    frameworks: string[]
    architecture_patterns: string[]
  }
  suggestions: string[]
}

// Staleness check types (P5-025)
export interface StalenessInfo {
  is_stale: boolean
  staleness_level: 'none' | 'low' | 'medium' | 'high'
  reason?: string
  recommendation?: string
  last_checked: string
}

export interface StalenessReport {
  project_id: string
  prompt_id?: string
  staleness: StalenessInfo
  changes_since_prompt: {
    files_added: number
    files_modified: number
    files_deleted: number
    new_dependencies: string[]
  }
}

// Helper functions
export function getCreationMethodDisplayName(method: PromptCreationMethod): string {
  switch (method) {
    case 'Template':
      return 'From Template'
    case 'LLMGenerated':
      return 'AI Generated'
    case 'Manual':
      return 'Manual'
    case 'Hybrid':
      return 'Hybrid'
    default:
      return method
  }
}

export function getStalenessColor(level: StalenessInfo['staleness_level']): string {
  switch (level) {
    case 'none':
      return 'bg-green-100 text-green-700 dark:bg-green-900 dark:text-green-300'
    case 'low':
      return 'bg-yellow-100 text-yellow-700 dark:bg-yellow-900 dark:text-yellow-300'
    case 'medium':
      return 'bg-orange-100 text-orange-700 dark:bg-orange-900 dark:text-orange-300'
    case 'high':
      return 'bg-red-100 text-red-700 dark:bg-red-900 dark:text-red-300'
    default:
      return 'bg-gray-100 text-gray-700 dark:bg-gray-700 dark:text-gray-300'
  }
}
