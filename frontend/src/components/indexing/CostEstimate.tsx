import type { CostEstimate as CostEstimateType } from '@/types/project'
import { DollarSign, FileCode, Clock, Cpu } from 'lucide-react'
import { Skeleton } from '@/components/ui/Skeleton'

interface CostEstimateProps {
  estimate: CostEstimateType | null
  isLoading?: boolean
  error?: Error | null
}

export function CostEstimate({ estimate, isLoading, error }: CostEstimateProps) {
  if (isLoading) {
    return (
      <div className="bg-white rounded-lg border border-gray-200 p-4">
        <h4 className="text-sm font-medium text-gray-700 mb-3">Cost Estimate</h4>
        <div className="grid grid-cols-2 gap-4">
          <Skeleton className="h-16" />
          <Skeleton className="h-16" />
          <Skeleton className="h-16" />
          <Skeleton className="h-16" />
        </div>
      </div>
    )
  }

  if (error) {
    return (
      <div className="bg-red-50 border border-red-200 rounded-lg p-4">
        <p className="text-sm text-red-700">
          Failed to load cost estimate: {error.message}
        </p>
      </div>
    )
  }

  if (!estimate) {
    return null
  }

  const formatDuration = (seconds: number) => {
    if (seconds < 60) return `${seconds}s`
    if (seconds < 3600) return `${Math.round(seconds / 60)}m`
    return `${Math.round(seconds / 3600)}h ${Math.round((seconds % 3600) / 60)}m`
  }

  const formatNumber = (num: number) => {
    if (num >= 1000000) return `${(num / 1000000).toFixed(1)}M`
    if (num >= 1000) return `${(num / 1000).toFixed(1)}K`
    return num.toString()
  }

  return (
    <div className="bg-white rounded-lg border border-gray-200 p-4">
      <h4 className="text-sm font-medium text-gray-700 mb-3">Cost Estimate</h4>
      <div className="grid grid-cols-2 gap-4">
        <div className="bg-gray-50 rounded-lg p-3">
          <div className="flex items-center gap-2 text-gray-500 mb-1">
            <FileCode className="h-4 w-4" />
            <span className="text-xs">Files</span>
          </div>
          <div className="text-xl font-bold text-gray-900">
            {formatNumber(estimate.total_files)}
          </div>
          <div className="text-xs text-gray-500">
            {formatNumber(estimate.total_lines)} lines
          </div>
        </div>

        <div className="bg-gray-50 rounded-lg p-3">
          <div className="flex items-center gap-2 text-gray-500 mb-1">
            <Cpu className="h-4 w-4" />
            <span className="text-xs">Entities</span>
          </div>
          <div className="text-xl font-bold text-gray-900">
            {formatNumber(estimate.estimated_entities)}
          </div>
          <div className="text-xs text-gray-500">functions, classes, etc.</div>
        </div>

        <div className="bg-gray-50 rounded-lg p-3">
          <div className="flex items-center gap-2 text-gray-500 mb-1">
            <Clock className="h-4 w-4" />
            <span className="text-xs">Est. Time</span>
          </div>
          <div className="text-xl font-bold text-gray-900">
            {formatDuration(estimate.estimated_time_seconds)}
          </div>
          <div className="text-xs text-gray-500">approximate</div>
        </div>

        <div className="bg-blue-50 rounded-lg p-3">
          <div className="flex items-center gap-2 text-blue-600 mb-1">
            <DollarSign className="h-4 w-4" />
            <span className="text-xs">LLM Cost</span>
          </div>
          <div className="text-xl font-bold text-blue-700">
            ${estimate.estimated_llm_cost.toFixed(2)}
          </div>
          <div className="text-xs text-blue-600">for enrichment</div>
        </div>
      </div>

      <p className="mt-3 text-xs text-gray-500">
        * Costs are estimated based on file count and may vary. LLM enrichment is optional.
      </p>
    </div>
  )
}
