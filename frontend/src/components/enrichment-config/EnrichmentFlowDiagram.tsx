// Enrichment Flow Diagram - Visual representation of Two-Step Enrichment
// Shows: Classification (Step 1) → Deep Enrichment (Step 2)

import { Tag, FileEdit, ArrowRight } from 'lucide-react'

interface EnrichmentFlowDiagramProps {
  classificationTemplateCount: number
  enrichmentTemplateCount: number
  ruleCount: number
  activeStep?: 'classification' | 'enrichment' | null
}

export function EnrichmentFlowDiagram({
  classificationTemplateCount,
  enrichmentTemplateCount,
  ruleCount,
  activeStep = null,
}: EnrichmentFlowDiagramProps) {
  return (
    <div className="bg-gradient-to-r from-purple-50 to-blue-50 border border-purple-200 rounded-lg p-4">
      <div className="text-xs font-medium text-purple-700 mb-3">
        Two-Step Enrichment Flow
      </div>

      <div className="flex items-center gap-3">
        {/* Step 1: Classification */}
        <div
          className={`flex-1 p-3 rounded-lg border-2 transition-all ${
            activeStep === 'classification'
              ? 'border-purple-500 bg-purple-100 shadow-sm'
              : 'border-purple-200 bg-white'
          }`}
        >
          <div className="flex items-center gap-2 mb-1">
            <div className={`p-1.5 rounded ${
              activeStep === 'classification' ? 'bg-purple-500' : 'bg-purple-400'
            }`}>
              <Tag className="h-3 w-3 text-white" />
            </div>
            <span className="text-sm font-semibold text-purple-900">Step 1</span>
          </div>
          <div className="text-xs text-purple-700 font-medium">Classification</div>
          <div className="text-xs text-purple-600 mt-1">
            {classificationTemplateCount} template{classificationTemplateCount !== 1 ? 's' : ''}
          </div>
        </div>

        {/* Arrow */}
        <ArrowRight className="h-5 w-5 text-purple-400 flex-shrink-0" />

        {/* Step 2: Deep Enrichment */}
        <div
          className={`flex-1 p-3 rounded-lg border-2 transition-all ${
            activeStep === 'enrichment'
              ? 'border-blue-500 bg-blue-100 shadow-sm'
              : 'border-blue-200 bg-white'
          }`}
        >
          <div className="flex items-center gap-2 mb-1">
            <div className={`p-1.5 rounded ${
              activeStep === 'enrichment' ? 'bg-blue-500' : 'bg-blue-400'
            }`}>
              <FileEdit className="h-3 w-3 text-white" />
            </div>
            <span className="text-sm font-semibold text-blue-900">Step 2</span>
          </div>
          <div className="text-xs text-blue-700 font-medium">Deep Enrichment</div>
          <div className="text-xs text-blue-600 mt-1">
            {enrichmentTemplateCount} template{enrichmentTemplateCount !== 1 ? 's' : ''}, {ruleCount} rule{ruleCount !== 1 ? 's' : ''}
          </div>
        </div>
      </div>

      {/* Flow explanation */}
      <div className="mt-3 text-xs text-gray-500">
        Nodes are classified first, then enriched based on their classification.
      </div>
    </div>
  )
}
