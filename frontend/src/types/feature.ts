// P7-029: Feature types for business context clustering

export type FeatureCriticality = 'critical' | 'high' | 'medium' | 'low'
export type FeatureAssignmentMethod = 'Manual' | 'Pattern' | 'LLM' | 'Inherited'

export interface Feature {
  code: string
  name: string
  description: string
  criticality: FeatureCriticality
  owner_team?: string
  package_patterns: string[]
  keywords: string[]
  display_order: number
  /** Parent feature code for hierarchical structure (null for root features) */
  parent_code?: string | null
  /** Depth in hierarchy (0 for root features) */
  depth: number
  /** Child feature codes */
  children: string[]
  created_at: number
  modified_at: number
}

export interface CreateFeatureRequest {
  code: string
  name: string
  description: string
  criticality?: FeatureCriticality
  owner_team?: string
  package_patterns?: string[]
  keywords?: string[]
  /** Parent feature code for hierarchical structure (null for root features) */
  parent_code?: string | null
}

export interface UpdateFeatureRequest {
  name?: string
  description?: string
  criticality?: FeatureCriticality
  owner_team?: string
  package_patterns?: string[]
  keywords?: string[]
  display_order?: number
  /** Parent feature code (null to make root, string to set parent) */
  parent_code?: string | null
}

export interface FeatureAssignment {
  entity_qualified_name: string
  entity_type: string
  feature_code: string
  confidence: number
  assignment_method: string
  assigned_at: number
  assigned_by: string
}

export interface AssignFeatureRequest {
  entity_qualified_name: string
  assignment_method?: FeatureAssignmentMethod
  confidence?: number
}

export interface FeatureListResponse {
  features: Feature[]
  total: number
}

// Clustering analysis types
export interface AssignmentBreakdown {
  manual: number
  pattern: number
  llm: number
  inherited: number
}

export interface FeatureClusterInfo {
  code: string
  name: string
  entity_count: number
  class_count: number
  method_count: number
  module_count: number
  avg_confidence: number
  assignment_breakdown: AssignmentBreakdown
}

export interface CrossFeatureDependency {
  from_feature: string
  to_feature: string
  call_count: number
}

export interface FeatureClusteringReport {
  project_id: string
  total_entities: number
  assigned_entities: number
  unassigned_entities: number
  features: FeatureClusterInfo[]
  cross_feature_dependencies: CrossFeatureDependency[]
}

export interface UnassignedEntity {
  qualified_name: string
  entity_type: string
  name: string
  file_path?: string
}

// P9-008: Bulk import types
export interface BulkImportFeaturesRequest {
  /** Raw text with features in indented format */
  text: string
  /** Number of spaces per indent level (default: 2) */
  indent_size?: number
  /** Whether to clear existing features first */
  clear_existing?: boolean
}

export interface ParseErrorInfo {
  line: number
  message: string
  content: string
}

export interface CreateErrorInfo {
  feature_code: string
  message: string
}

export interface BulkImportFeaturesResponse {
  /** Number of features successfully created */
  created_count: number
  /** Number of features that failed to create */
  failed_count: number
  /** Parse errors (if any) */
  parse_errors: ParseErrorInfo[]
  /** Creation errors (if any) */
  create_errors: CreateErrorInfo[]
  /** Successfully created feature codes */
  created_features: string[]
}

// Helper functions
export function getCriticalityColor(criticality: FeatureCriticality): string {
  switch (criticality) {
    case 'critical':
      return 'bg-red-100 text-red-700 dark:bg-red-900 dark:text-red-300'
    case 'high':
      return 'bg-orange-100 text-orange-700 dark:bg-orange-900 dark:text-orange-300'
    case 'medium':
      return 'bg-yellow-100 text-yellow-700 dark:bg-yellow-900 dark:text-yellow-300'
    case 'low':
      return 'bg-green-100 text-green-700 dark:bg-green-900 dark:text-green-300'
    default:
      return 'bg-gray-100 text-gray-700 dark:bg-gray-700 dark:text-gray-300'
  }
}

export function getCriticalityDisplayName(criticality: FeatureCriticality): string {
  return criticality.charAt(0).toUpperCase() + criticality.slice(1)
}
