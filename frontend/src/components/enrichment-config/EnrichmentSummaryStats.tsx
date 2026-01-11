// Enrichment Summary Stats component
// Displays total entities, breakdown by type, estimated cost and time

import { useMemo } from 'react'
import { AlertTriangle, DollarSign, Clock, Layers } from 'lucide-react'
import type { EnrichmentPlan } from '@/types/enrichment'

interface EnrichmentSummaryStatsProps {
  plan: EnrichmentPlan | undefined
  isLoading?: boolean
}

export function EnrichmentSummaryStats({
  plan,
  isLoading = false,
}: EnrichmentSummaryStatsProps) {
  // Calculate issues count
  const issuesCount = useMemo(() => {
    if (!plan) return 0
    return plan.entity_types.reduce((acc, type) => {
      // Count missing templates
      if (!type.active_template && (!type.active_templates || type.active_templates.length === 0)) {
        acc++
      }
      // Count rule conflicts
      if (type.rule_conflicts > 0) {
        acc += type.rule_conflicts
      }
      return acc
    }, 0)
  }, [plan])

  if (isLoading) {
    return (
      <div className="bg-white rounded-lg border border-gray-200 p-4 animate-pulse">
        <div className="h-4 bg-gray-200 rounded w-1/3 mb-3"></div>
        <div className="grid grid-cols-4 gap-3">
          {[1, 2, 3, 4].map((i) => (
            <div key={i} className="h-16 bg-gray-100 rounded"></div>
          ))}
        </div>
      </div>
    )
  }

  if (!plan) {
    return (
      <div className="bg-gray-50 rounded-lg border border-gray-200 p-4 text-center text-gray-500">
        <Layers className="h-6 w-6 mx-auto mb-2 text-gray-400" />
        <p className="text-sm">No enrichment plan available</p>
      </div>
    )
  }

  // Calculate breakdown by entity type
  const getEntityCount = (type: string) =>
    plan.entity_types.find(t => t.type === type)?.entities_count || 0

  const classesCount = getEntityCount('Class')
  const methodsCount = getEntityCount('Method')
  const modulesCount = getEntityCount('Module')

  return (
    <div className="bg-white rounded-lg border border-gray-200 p-4">
      {/* Header */}
      <div className="flex items-center justify-between mb-3">
        <h3 className="text-sm font-medium text-gray-700">Enrichment Summary</h3>
        {issuesCount > 0 && (
          <div className="flex items-center gap-1 text-amber-600 text-xs">
            <AlertTriangle className="h-3.5 w-3.5" />
            <span>{issuesCount} issue{issuesCount !== 1 ? 's' : ''} detected</span>
          </div>
        )}
      </div>

      {/* Stats grid */}
      <div className="grid grid-cols-5 gap-2">
        {/* Total entities */}
        <div className="text-center p-2 bg-gray-50 rounded">
          <div className="text-2xl font-bold text-gray-900">{plan.total_entities}</div>
          <div className="text-xs text-gray-500">Total</div>
        </div>

        {/* Classes */}
        <div className="text-center p-2 bg-blue-50 rounded">
          <div className="text-2xl font-bold text-blue-700">{classesCount}</div>
          <div className="text-xs text-blue-600">Classes</div>
        </div>

        {/* Methods */}
        <div className="text-center p-2 bg-green-50 rounded">
          <div className="text-2xl font-bold text-green-700">{methodsCount}</div>
          <div className="text-xs text-green-600">Methods</div>
        </div>

        {/* Modules */}
        <div className="text-center p-2 bg-purple-50 rounded">
          <div className="text-2xl font-bold text-purple-700">{modulesCount}</div>
          <div className="text-xs text-purple-600">Modules</div>
        </div>

        {/* Cost */}
        <div className="text-center p-2 bg-amber-50 rounded">
          <div className="text-2xl font-bold text-amber-700 flex items-center justify-center gap-0.5">
            <DollarSign className="h-4 w-4" />
            {plan.total_cost.toFixed(2)}
          </div>
          <div className="text-xs text-amber-600">Est. Cost</div>
        </div>
      </div>

      {/* Time estimate */}
      <div className="mt-3 flex items-center justify-end gap-1 text-xs text-gray-500">
        <Clock className="h-3 w-3" />
        <span>~{plan.estimated_time_minutes} min estimated</span>
      </div>
    </div>
  )
}
