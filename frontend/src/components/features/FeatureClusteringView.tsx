// P7-031: FeatureClusteringView - Display classes grouped by feature
import { useState, useEffect } from 'react'
import { Button } from '@/components/ui/Button'
import { Skeleton } from '@/components/ui/Skeleton'
import { featuresApi } from '@/services/api/features'
import type { FeatureClusteringReport, FeatureClusterInfo, CrossFeatureDependency } from '@/types/feature'

interface FeatureClusteringViewProps {
  projectId: string
  onAssignEntity?: (featureCode: string) => void
}

export function FeatureClusteringView({ projectId, onAssignEntity }: FeatureClusteringViewProps) {
  const [report, setReport] = useState<FeatureClusteringReport | null>(null)
  const [loading, setLoading] = useState(true)
  const [error, setError] = useState<string | null>(null)
  const [expandedFeature, setExpandedFeature] = useState<string | null>(null)

  useEffect(() => {
    loadReport()
  }, [projectId])

  const loadReport = async () => {
    setLoading(true)
    setError(null)
    try {
      const data = await featuresApi.getClusteringReport(projectId)
      setReport(data)
    } catch (e: any) {
      // Don't show error for 404 - handled gracefully in API
      if (e?.response?.status !== 404) {
        setError('Failed to load clustering report')
        console.error(e)
      }
    } finally {
      setLoading(false)
    }
  }

  if (loading) {
    return (
      <div className="space-y-4">
        <Skeleton className="h-32" />
        <Skeleton className="h-48" />
        <Skeleton className="h-48" />
      </div>
    )
  }

  if (error) {
    return (
      <div className="text-center py-8 text-red-500">
        {error}
        <Button variant="outline" className="mt-4" onClick={loadReport}>
          Retry
        </Button>
      </div>
    )
  }

  if (!report) return null

  const assignmentPercentage = report.total_entities > 0
    ? Math.round((report.assigned_entities / report.total_entities) * 100)
    : 0

  return (
    <div className="space-y-6">
      {/* Summary Stats */}
      <div className="grid grid-cols-4 gap-4">
        <StatCard
          label="Total Entities"
          value={report.total_entities}
        />
        <StatCard
          label="Assigned"
          value={report.assigned_entities}
          color="text-green-600"
        />
        <StatCard
          label="Unassigned"
          value={report.unassigned_entities}
          color="text-orange-600"
        />
        <StatCard
          label="Coverage"
          value={`${assignmentPercentage}%`}
          color={assignmentPercentage > 80 ? 'text-green-600' : assignmentPercentage > 50 ? 'text-yellow-600' : 'text-red-600'}
        />
      </div>

      {/* Coverage Bar */}
      <div className="bg-white dark:bg-gray-800 rounded-lg border border-gray-200 dark:border-gray-700 p-4">
        <div className="flex items-center justify-between mb-2">
          <span className="text-sm font-medium text-gray-700 dark:text-gray-300">
            Feature Assignment Coverage
          </span>
          <span className="text-sm text-gray-500">{assignmentPercentage}%</span>
        </div>
        <div className="w-full bg-gray-200 dark:bg-gray-700 rounded-full h-3">
          <div
            className="bg-blue-500 h-3 rounded-full transition-all"
            style={{ width: `${assignmentPercentage}%` }}
          />
        </div>
      </div>

      {/* Feature Clusters */}
      <div className="space-y-4">
        <h3 className="text-lg font-medium text-gray-900 dark:text-gray-100">
          Feature Clusters
        </h3>

        {report.features.length === 0 ? (
          <div className="text-center py-8 text-gray-500 dark:text-gray-400">
            No features defined yet. Create features to start clustering code.
          </div>
        ) : (
          <div className="space-y-3">
            {report.features.map((cluster) => (
              <FeatureClusterCard
                key={cluster.code}
                cluster={cluster}
                isExpanded={expandedFeature === cluster.code}
                onToggle={() => setExpandedFeature(
                  expandedFeature === cluster.code ? null : cluster.code
                )}
                onAssign={onAssignEntity}
              />
            ))}
          </div>
        )}
      </div>

      {/* Cross-Feature Dependencies */}
      {report.cross_feature_dependencies.length > 0 && (
        <div className="space-y-4">
          <h3 className="text-lg font-medium text-gray-900 dark:text-gray-100">
            Cross-Feature Dependencies
          </h3>
          <div className="bg-white dark:bg-gray-800 rounded-lg border border-gray-200 dark:border-gray-700 p-4">
            <table className="w-full text-sm">
              <thead>
                <tr className="text-left text-gray-500 dark:text-gray-400">
                  <th className="pb-2">From</th>
                  <th className="pb-2">To</th>
                  <th className="pb-2 text-right">Calls</th>
                </tr>
              </thead>
              <tbody className="divide-y divide-gray-100 dark:divide-gray-700">
                {report.cross_feature_dependencies.map((dep, index) => (
                  <DependencyRow key={index} dependency={dep} />
                ))}
              </tbody>
            </table>
          </div>
        </div>
      )}
    </div>
  )
}

// Stat Card Component
function StatCard({ label, value, color }: { label: string; value: number | string; color?: string }) {
  return (
    <div className="bg-white dark:bg-gray-800 rounded-lg border border-gray-200 dark:border-gray-700 p-4">
      <div className="text-sm text-gray-500 dark:text-gray-400">{label}</div>
      <div className={`text-2xl font-bold ${color || 'text-gray-900 dark:text-gray-100'}`}>
        {value}
      </div>
    </div>
  )
}

// Feature Cluster Card
interface FeatureClusterCardProps {
  cluster: FeatureClusterInfo
  isExpanded: boolean
  onToggle: () => void
  onAssign?: (featureCode: string) => void
}

function FeatureClusterCard({ cluster, isExpanded, onToggle, onAssign }: FeatureClusterCardProps) {
  return (
    <div className="bg-white dark:bg-gray-800 rounded-lg border border-gray-200 dark:border-gray-700 overflow-hidden">
      {/* Header */}
      <div
        className="p-4 cursor-pointer hover:bg-gray-50 dark:hover:bg-gray-700/50"
        onClick={onToggle}
      >
        <div className="flex items-center justify-between">
          <div className="flex items-center gap-3">
            <span className="font-mono text-sm font-medium text-blue-600 dark:text-blue-400">
              {cluster.code}
            </span>
            <span className="text-gray-900 dark:text-gray-100 font-medium">
              {cluster.name}
            </span>
          </div>
          <div className="flex items-center gap-4">
            <span className="text-sm text-gray-500">
              {cluster.entity_count} entities
            </span>
            <svg
              className={`w-5 h-5 text-gray-400 transition-transform ${isExpanded ? 'rotate-180' : ''}`}
              fill="none"
              viewBox="0 0 24 24"
              stroke="currentColor"
            >
              <path strokeLinecap="round" strokeLinejoin="round" strokeWidth={2} d="M19 9l-7 7-7-7" />
            </svg>
          </div>
        </div>

        {/* Entity type breakdown */}
        <div className="flex gap-4 mt-2 text-sm text-gray-500">
          <span>{cluster.class_count} classes</span>
          <span>{cluster.method_count} methods</span>
          <span>{cluster.module_count} modules</span>
          <span className="text-blue-500">
            {Math.round(cluster.avg_confidence * 100)}% avg confidence
          </span>
        </div>
      </div>

      {/* Expanded Details */}
      {isExpanded && (
        <div className="border-t border-gray-200 dark:border-gray-700 p-4 bg-gray-50 dark:bg-gray-800/50">
          <div className="grid grid-cols-2 gap-4">
            {/* Assignment Breakdown */}
            <div>
              <h4 className="text-sm font-medium text-gray-700 dark:text-gray-300 mb-2">
                Assignment Methods
              </h4>
              <div className="space-y-1 text-sm">
                <div className="flex justify-between">
                  <span className="text-gray-500">Manual</span>
                  <span className="font-medium">{cluster.assignment_breakdown.manual}</span>
                </div>
                <div className="flex justify-between">
                  <span className="text-gray-500">Pattern Match</span>
                  <span className="font-medium">{cluster.assignment_breakdown.pattern}</span>
                </div>
                <div className="flex justify-between">
                  <span className="text-gray-500">LLM</span>
                  <span className="font-medium">{cluster.assignment_breakdown.llm}</span>
                </div>
                <div className="flex justify-between">
                  <span className="text-gray-500">Inherited</span>
                  <span className="font-medium">{cluster.assignment_breakdown.inherited}</span>
                </div>
              </div>
            </div>

            {/* Actions */}
            <div className="flex flex-col justify-end">
              {onAssign && (
                <Button
                  variant="outline"
                  size="sm"
                  onClick={(e) => {
                    e.stopPropagation()
                    onAssign(cluster.code)
                  }}
                >
                  Assign Entities
                </Button>
              )}
            </div>
          </div>
        </div>
      )}
    </div>
  )
}

// Dependency Row
function DependencyRow({ dependency }: { dependency: CrossFeatureDependency }) {
  return (
    <tr>
      <td className="py-2 font-mono text-blue-600 dark:text-blue-400">
        {dependency.from_feature}
      </td>
      <td className="py-2 font-mono text-blue-600 dark:text-blue-400">
        {dependency.to_feature}
      </td>
      <td className="py-2 text-right font-medium">
        {dependency.call_count}
      </td>
    </tr>
  )
}

export default FeatureClusteringView
