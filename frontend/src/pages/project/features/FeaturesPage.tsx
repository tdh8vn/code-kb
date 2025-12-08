// P7-029: FeaturesPage - List and manage features
import { useState, useEffect } from 'react'
import { useParams } from 'react-router-dom'
import { Button } from '@/components/ui/Button'
import { Modal } from '@/components/ui/Modal'
import { Skeleton } from '@/components/ui/Skeleton'
import { FeatureForm, FeatureClusteringView } from '@/components/features'
import { featuresApi } from '@/services/api/features'
import type { Feature, CreateFeatureRequest, UpdateFeatureRequest } from '@/types/feature'
import { getCriticalityColor, getCriticalityDisplayName } from '@/types/feature'

type ViewMode = 'list' | 'clustering'

export function FeaturesPage() {
  const { id: projectId } = useParams<{ id: string }>()

  const [features, setFeatures] = useState<Feature[]>([])
  const [loading, setLoading] = useState(true)
  const [error, setError] = useState<string | null>(null)
  const [viewMode, setViewMode] = useState<ViewMode>('list')

  // Modal states
  const [showCreateModal, setShowCreateModal] = useState(false)
  const [showEditModal, setShowEditModal] = useState(false)
  const [editingFeature, setEditingFeature] = useState<Feature | null>(null)
  const [saving, setSaving] = useState(false)

  useEffect(() => {
    loadFeatures()
  }, [projectId])

  const loadFeatures = async () => {
    if (!projectId) return
    setLoading(true)
    setError(null)
    try {
      const response = await featuresApi.list(projectId)
      setFeatures(response.features)
    } catch (e) {
      setError('Failed to load features')
      console.error(e)
    } finally {
      setLoading(false)
    }
  }

  const handleCreate = async (data: CreateFeatureRequest | UpdateFeatureRequest) => {
    if (!projectId) return
    setSaving(true)
    try {
      await featuresApi.create(projectId, data as CreateFeatureRequest)
      setShowCreateModal(false)
      await loadFeatures()
    } catch (e) {
      console.error('Failed to create feature:', e)
    } finally {
      setSaving(false)
    }
  }

  const handleUpdate = async (data: CreateFeatureRequest | UpdateFeatureRequest) => {
    if (!projectId || !editingFeature) return
    setSaving(true)
    try {
      await featuresApi.update(projectId, editingFeature.code, data as UpdateFeatureRequest)
      setShowEditModal(false)
      setEditingFeature(null)
      await loadFeatures()
    } catch (e) {
      console.error('Failed to update feature:', e)
    } finally {
      setSaving(false)
    }
  }

  const handleDelete = async (feature: Feature) => {
    if (!projectId) return
    if (!confirm(`Delete feature "${feature.name}"? This will remove all entity assignments.`)) return
    try {
      await featuresApi.delete(projectId, feature.code)
      await loadFeatures()
    } catch (e) {
      console.error('Failed to delete feature:', e)
    }
  }

  const openEditModal = (feature: Feature) => {
    setEditingFeature(feature)
    setShowEditModal(true)
  }

  return (
    <div className="p-6 max-w-6xl mx-auto">
      {/* Header */}
      <div className="flex items-center justify-between mb-6">
        <div>
          <h1 className="text-2xl font-bold text-gray-900 dark:text-gray-100">
            Business Features
          </h1>
          <p className="text-gray-600 dark:text-gray-400 mt-1">
            Define business features to organize and cluster your code
          </p>
        </div>
        <div className="flex gap-2">
          {/* View Mode Toggle */}
          <div className="flex rounded-lg border border-gray-200 dark:border-gray-700 overflow-hidden">
            <button
              onClick={() => setViewMode('list')}
              className={`px-4 py-2 text-sm font-medium transition-colors ${
                viewMode === 'list'
                  ? 'bg-blue-500 text-white'
                  : 'bg-white dark:bg-gray-800 text-gray-700 dark:text-gray-300 hover:bg-gray-50 dark:hover:bg-gray-700'
              }`}
            >
              List
            </button>
            <button
              onClick={() => setViewMode('clustering')}
              className={`px-4 py-2 text-sm font-medium transition-colors ${
                viewMode === 'clustering'
                  ? 'bg-blue-500 text-white'
                  : 'bg-white dark:bg-gray-800 text-gray-700 dark:text-gray-300 hover:bg-gray-50 dark:hover:bg-gray-700'
              }`}
            >
              Clustering
            </button>
          </div>
          <Button onClick={() => setShowCreateModal(true)}>
            Create Feature
          </Button>
        </div>
      </div>

      {/* Content */}
      {viewMode === 'list' ? (
        <>
          {loading ? (
            <div className="space-y-4">
              {[1, 2, 3].map((i) => (
                <Skeleton key={i} className="h-24" />
              ))}
            </div>
          ) : error ? (
            <div className="text-center py-12 text-red-500">{error}</div>
          ) : features.length === 0 ? (
            <div className="text-center py-12">
              <div className="w-16 h-16 bg-gray-100 dark:bg-gray-800 rounded-full flex items-center justify-center mx-auto mb-4">
                <svg className="w-8 h-8 text-gray-400" fill="none" viewBox="0 0 24 24" stroke="currentColor">
                  <path strokeLinecap="round" strokeLinejoin="round" strokeWidth={2} d="M19 11H5m14 0a2 2 0 012 2v6a2 2 0 01-2 2H5a2 2 0 01-2-2v-6a2 2 0 012-2m14 0V9a2 2 0 00-2-2M5 11V9a2 2 0 012-2m0 0V5a2 2 0 012-2h6a2 2 0 012 2v2M7 7h10" />
                </svg>
              </div>
              <p className="text-gray-500 dark:text-gray-400 mb-4">
                No features defined. Create features to organize your codebase by business capabilities.
              </p>
              <Button onClick={() => setShowCreateModal(true)}>
                Create First Feature
              </Button>
            </div>
          ) : (
            <div className="space-y-4">
              {features.map((feature) => (
                <FeatureCard
                  key={feature.code}
                  feature={feature}
                  onEdit={() => openEditModal(feature)}
                  onDelete={() => handleDelete(feature)}
                />
              ))}
            </div>
          )}
        </>
      ) : (
        projectId && <FeatureClusteringView projectId={projectId} />
      )}

      {/* Create Modal */}
      <Modal
        open={showCreateModal}
        onOpenChange={setShowCreateModal}
        title="Create Feature"
      >
        <FeatureForm
          onSave={handleCreate}
          onCancel={() => setShowCreateModal(false)}
          isLoading={saving}
        />
      </Modal>

      {/* Edit Modal */}
      <Modal
        open={showEditModal}
        onOpenChange={(open) => {
          setShowEditModal(open)
          if (!open) setEditingFeature(null)
        }}
        title="Edit Feature"
      >
        {editingFeature && (
          <FeatureForm
            feature={editingFeature}
            onSave={handleUpdate}
            onCancel={() => {
              setShowEditModal(false)
              setEditingFeature(null)
            }}
            isLoading={saving}
          />
        )}
      </Modal>
    </div>
  )
}

// Feature Card Component
interface FeatureCardProps {
  feature: Feature
  onEdit: () => void
  onDelete: () => void
}

function FeatureCard({ feature, onEdit, onDelete }: FeatureCardProps) {
  return (
    <div className="p-4 bg-white dark:bg-gray-800 border border-gray-200 dark:border-gray-700 rounded-lg">
      <div className="flex items-start justify-between">
        <div className="flex-1">
          <div className="flex items-center gap-2">
            <span className="font-mono text-sm font-medium text-blue-600 dark:text-blue-400">
              {feature.code}
            </span>
            <h3 className="font-medium text-gray-900 dark:text-gray-100">
              {feature.name}
            </h3>
            <span className={`px-2 py-0.5 text-xs rounded ${getCriticalityColor(feature.criticality)}`}>
              {getCriticalityDisplayName(feature.criticality)}
            </span>
          </div>
          <p className="mt-1 text-sm text-gray-600 dark:text-gray-400">
            {feature.description}
          </p>

          {/* Additional Info */}
          <div className="mt-2 flex flex-wrap gap-2">
            {feature.owner_team && (
              <span className="text-xs text-gray-500 dark:text-gray-400">
                Team: {feature.owner_team}
              </span>
            )}
            {feature.package_patterns.length > 0 && (
              <span className="text-xs text-gray-500 dark:text-gray-400">
                {feature.package_patterns.length} patterns
              </span>
            )}
            {feature.keywords.length > 0 && (
              <span className="text-xs text-gray-500 dark:text-gray-400">
                {feature.keywords.length} keywords
              </span>
            )}
          </div>

          {/* Keywords preview */}
          {feature.keywords.length > 0 && (
            <div className="mt-2 flex flex-wrap gap-1">
              {feature.keywords.slice(0, 5).map((kw) => (
                <span
                  key={kw}
                  className="px-2 py-0.5 text-xs bg-gray-100 dark:bg-gray-700 text-gray-600 dark:text-gray-400 rounded"
                >
                  {kw}
                </span>
              ))}
              {feature.keywords.length > 5 && (
                <span className="text-xs text-gray-400">
                  +{feature.keywords.length - 5} more
                </span>
              )}
            </div>
          )}
        </div>

        <div className="flex items-center gap-2">
          <Button variant="ghost" size="sm" onClick={onEdit}>
            Edit
          </Button>
          <Button
            variant="ghost"
            size="sm"
            onClick={onDelete}
            className="text-red-500 hover:text-red-700"
          >
            Delete
          </Button>
        </div>
      </div>
    </div>
  )
}

export default FeaturesPage
