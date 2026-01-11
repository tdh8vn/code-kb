// Enrichment Config components barrel export

export { EnrichmentFlowDiagram } from './EnrichmentFlowDiagram'
export { EnrichmentSummaryStats } from './EnrichmentSummaryStats'
export { ClassificationTab } from './ClassificationTab'
export { EnrichmentTab } from './EnrichmentTab'
export { EnrichmentConfigPanel } from './EnrichmentConfigPanel'
export { EnrichmentPreviewPanel } from './EnrichmentPreviewPanel'

// Types
export interface HighlightState {
  templateId: string | null
  ruleId: string | null
  classification: string | null
}
