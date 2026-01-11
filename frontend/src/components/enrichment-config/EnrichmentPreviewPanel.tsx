// P9-040: EnrichmentPreviewPanel - Right preview panel showing enrichment plan and summary
// Shows summary stats, enrichment plan viewer with highlighting

import { Button } from '@/components/ui/Button'
import { EnrichmentSummaryStats } from './EnrichmentSummaryStats'
import { EnrichmentPlanViewer } from '@/components/enrichment'
import type { EnrichmentPlan } from '@/types/enrichment'
import type { HighlightState } from './index'
import { Play } from 'lucide-react'

interface EnrichmentPreviewPanelProps {
  projectId: string
  plan: EnrichmentPlan | undefined
  highlightState: HighlightState
  onStartEnrichment: () => void
  isStartingEnrichment?: boolean
}

export function EnrichmentPreviewPanel({
  projectId,
  plan,
  highlightState,
  onStartEnrichment,
  isStartingEnrichment = false,
}: EnrichmentPreviewPanelProps) {
  return (
    <div className="h-full flex flex-col bg-white dark:bg-gray-800 border border-gray-200 dark:border-gray-700 rounded-lg overflow-hidden">
      {/* Summary Stats Header */}
      <div className="p-4 border-b border-gray-200 dark:border-gray-700">
        <EnrichmentSummaryStats plan={plan} isLoading={!plan} />
      </div>

      {/* Enrichment Plan Viewer */}
      <div className="flex-1 overflow-hidden p-4">
        {plan && (
          <EnrichmentPlanViewer
            projectId={projectId}
            plan={plan}
            highlightState={highlightState}
          />
        )}
        {!plan && (
          <div className="text-center py-8 text-gray-500">
            Loading enrichment plan...
          </div>
        )}
      </div>

      {/* Start Enrichment Button */}
      <div className="p-4 border-t border-gray-200 dark:border-gray-700 bg-gray-50 dark:bg-gray-900">
        <Button
          onClick={onStartEnrichment}
          disabled={isStartingEnrichment || !plan}
          className="w-full"
          size="lg"
        >
          <Play className="h-4 w-4 mr-2" />
          {isStartingEnrichment ? 'Starting...' : 'Start Enrichment'}
        </Button>
        {plan && plan.total_entities > 0 && (
          <p className="mt-2 text-xs text-center text-gray-500 dark:text-gray-400">
            Will enrich {plan.total_entities} entities • Est. ${plan.total_cost.toFixed(2)} • ~{plan.estimated_time_minutes} min
          </p>
        )}
      </div>
    </div>
  )
}
