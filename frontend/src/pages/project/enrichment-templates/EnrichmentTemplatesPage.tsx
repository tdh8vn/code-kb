// P7-035: EnrichmentTemplateListPage - List templates per entity type
// P9-040: Dynamic classification values from project configuration
import { useState, useEffect } from 'react'
import { useParams, Link } from 'react-router-dom'
import { Layout } from '@/components/layout'
import { Button } from '@/components/ui/Button'
import { Modal } from '@/components/ui/Modal'
import { Skeleton } from '@/components/ui/Skeleton'
import { TemplateEditor, TemplateFormData } from '@/components/enrichment-templates'
import { enrichmentTemplatesApi } from '@/services/api/enrichment-templates'
import { classificationTemplatesApi } from '@/services/api/classification-templates'
import type {
  EnrichmentTemplate,
  DefaultEnrichmentTemplate,
  EnrichmentEntityType,
} from '@/types/enrichment-template'
import { getEntityTypeDisplayName } from '@/types/enrichment-template'
import { ArrowLeft } from 'lucide-react'

type TabType = 'all' | 'Class' | 'Method' | 'Module'

export function EnrichmentTemplatesPage() {
  const { id: projectId } = useParams<{ id: string }>()

  const [templates, setTemplates] = useState<EnrichmentTemplate[]>([])
  const [defaultTemplates, setDefaultTemplates] = useState<DefaultEnrichmentTemplate[]>([])
  const [loading, setLoading] = useState(true)
  const [error, setError] = useState<string | null>(null)
  const [activeTab, setActiveTab] = useState<TabType>('all')

  // P9-040: Dynamic classification values from project classification templates
  const [availableClassifications, setAvailableClassifications] = useState<Record<string, string[]>>({})

  // Modal states
  const [showCreateModal, setShowCreateModal] = useState(false)
  const [showEditModal, setShowEditModal] = useState(false)
  const [showDefaultsModal, setShowDefaultsModal] = useState(false)
  const [editingTemplate, setEditingTemplate] = useState<EnrichmentTemplate | null>(null)
  const [selectedEntityType, setSelectedEntityType] = useState<EnrichmentEntityType>('Class')
  const [saving, setSaving] = useState(false)

  // Load templates and classifications
  useEffect(() => {
    loadTemplates()
    loadDefaultTemplates()
    loadAvailableClassifications()
  }, [projectId])

  const loadTemplates = async () => {
    if (!projectId) return
    setLoading(true)
    setError(null)
    try {
      const data = await enrichmentTemplatesApi.list(projectId)
      setTemplates(data)
    } catch (e) {
      setError('Failed to load templates')
      console.error(e)
    } finally {
      setLoading(false)
    }
  }

  const loadDefaultTemplates = async () => {
    try {
      const data = await enrichmentTemplatesApi.listDefaults()
      setDefaultTemplates(data)
    } catch (e) {
      console.error('Failed to load default templates:', e)
    }
  }

  // P9-040: Load available classification values for this project
  const loadAvailableClassifications = async () => {
    if (!projectId) return
    try {
      const classifications = await classificationTemplatesApi.getAvailableClassifications(projectId)
      setAvailableClassifications(classifications)
    } catch (e) {
      console.error('Failed to load classifications:', e)
      // Not critical - will fall back to hardcoded values
    }
  }

  const filteredTemplates = activeTab === 'all'
    ? templates
    : templates.filter(t => t.entity_type === activeTab)

  const handleCreateFromDefault = async (defaultTemplate: DefaultEnrichmentTemplate) => {
    if (!projectId) return
    setSaving(true)
    try {
      await enrichmentTemplatesApi.createFromDefault(projectId, {
        default_template_id: defaultTemplate.id,
      })
      setShowDefaultsModal(false)
      await loadTemplates()
    } catch (e) {
      console.error('Failed to create from default:', e)
    } finally {
      setSaving(false)
    }
  }

  const handleSaveTemplate = async (data: TemplateFormData) => {
    if (!projectId) return
    setSaving(true)
    try {
      if (editingTemplate) {
        await enrichmentTemplatesApi.update(projectId, editingTemplate.id, {
          template_name: data.template_name,
          template_version: data.template_version,
          system_prompt: data.system_prompt,
          prompt_template: data.prompt_template,
          required_fields: data.required_fields,
          custom_fields: data.custom_fields,
          // P9-030: Include output_fields and edge_rules
          output_fields: data.output_fields,
          edge_rules: data.edge_rules,
          // P9-031: Include priority
          priority: data.priority,
          // Include override_existing
          override_existing: data.override_existing,
        })
        setShowEditModal(false)
      } else {
        await enrichmentTemplatesApi.create(projectId, data)
        setShowCreateModal(false)
      }
      setEditingTemplate(null)
      await loadTemplates()
    } catch (e) {
      console.error('Failed to save template:', e)
    } finally {
      setSaving(false)
    }
  }

  const handleActivate = async (template: EnrichmentTemplate) => {
    if (!projectId) return
    try {
      await enrichmentTemplatesApi.activate(projectId, template.id)
      await loadTemplates()
    } catch (e) {
      console.error('Failed to activate template:', e)
    }
  }

  const handleDelete = async (template: EnrichmentTemplate) => {
    if (!projectId || template.is_system) return
    if (!confirm(`Delete template "${template.template_name}"?`)) return
    try {
      await enrichmentTemplatesApi.delete(projectId, template.id)
      await loadTemplates()
    } catch (e) {
      console.error('Failed to delete template:', e)
    }
  }

  const openEditModal = async (template: EnrichmentTemplate) => {
    if (!projectId) return
    try {
      // Fetch full template data (list only returns summary without output_fields, edge_rules, etc.)
      const fullTemplate = await enrichmentTemplatesApi.getById(projectId, template.id)
      setEditingTemplate(fullTemplate)
      setShowEditModal(true)
    } catch (e) {
      console.error('Failed to load template details:', e)
      // Fallback to summary data
      setEditingTemplate(template)
      setShowEditModal(true)
    }
  }

  const openCreateModal = (entityType: EnrichmentEntityType) => {
    setSelectedEntityType(entityType)
    setShowCreateModal(true)
  }

  return (
    <Layout>
      <div className="max-w-6xl mx-auto">
        {/* Back button */}
        <Link
          to={`/projects/${projectId}`}
          className="inline-flex items-center text-sm text-gray-500 hover:text-gray-700 mb-4"
        >
          <ArrowLeft className="h-4 w-4 mr-1" />
          Back to Project
        </Link>

        {/* Header */}
        <div className="flex items-center justify-between mb-6">
          <div>
            <h1 className="text-2xl font-bold text-gray-900 dark:text-gray-100">
              Enrichment Templates
            </h1>
            <p className="text-gray-600 dark:text-gray-400 mt-1">
              Customize what information the LLM extracts from your code
            </p>
          </div>
          <div className="flex gap-2">
            <Button variant="outline" onClick={() => setShowDefaultsModal(true)}>
              Import Default
            </Button>
            <Button onClick={() => openCreateModal('Class')}>
              Create Template
            </Button>
          </div>
        </div>

      {/* Tabs */}
      <div className="border-b border-gray-200 dark:border-gray-700 mb-6">
        <nav className="flex gap-4">
          {(['all', 'Class', 'Method', 'Module'] as TabType[]).map((tab) => (
            <button
              key={tab}
              onClick={() => setActiveTab(tab)}
              className={`pb-3 px-1 text-sm font-medium border-b-2 transition-colors ${
                activeTab === tab
                  ? 'border-blue-500 text-blue-600 dark:text-blue-400'
                  : 'border-transparent text-gray-500 hover:text-gray-700 dark:text-gray-400'
              }`}
            >
              {tab === 'all' ? 'All Templates' : getEntityTypeDisplayName(tab)}
              {tab !== 'all' && (
                <span className="ml-2 px-2 py-0.5 text-xs bg-gray-100 dark:bg-gray-800 rounded-full">
                  {templates.filter(t => t.entity_type === tab).length}
                </span>
              )}
            </button>
          ))}
        </nav>
      </div>

      {/* Content */}
      {loading ? (
        <div className="space-y-4">
          {[1, 2, 3].map((i) => (
            <Skeleton key={i} className="h-24" />
          ))}
        </div>
      ) : error ? (
        <div className="text-center py-12 text-red-500">{error}</div>
      ) : filteredTemplates.length === 0 ? (
        <div className="text-center py-12">
          <p className="text-gray-500 dark:text-gray-400 mb-4">
            No templates found. Create one or import from defaults.
          </p>
          <div className="flex justify-center gap-2">
            <Button variant="outline" onClick={() => setShowDefaultsModal(true)}>
              Import Default Template
            </Button>
          </div>
        </div>
      ) : (
        <div className="space-y-4">
          {filteredTemplates.map((template) => (
            <TemplateCard
              key={template.id}
              template={template}
              onEdit={() => openEditModal(template)}
              onActivate={() => handleActivate(template)}
              onDelete={() => handleDelete(template)}
            />
          ))}
        </div>
      )}

      {/* Create Modal */}
      <Modal
        open={showCreateModal}
        onOpenChange={setShowCreateModal}
        title="Create Enrichment Template"
        className="max-w-4xl w-[90vw]"
      >
        <TemplateEditor
          entityType={selectedEntityType}
          onSave={handleSaveTemplate}
          onCancel={() => setShowCreateModal(false)}
          isLoading={saving}
          availableClassifications={availableClassifications}
        />
      </Modal>

      {/* Edit Modal */}
      <Modal
        open={showEditModal}
        onOpenChange={(open) => {
          setShowEditModal(open)
          if (!open) setEditingTemplate(null)
        }}
        title="Edit Enrichment Template"
        className="max-w-4xl w-[90vw]"
      >
        {editingTemplate && (
          <TemplateEditor
            template={editingTemplate}
            onSave={handleSaveTemplate}
            onCancel={() => {
              setShowEditModal(false)
              setEditingTemplate(null)
            }}
            isLoading={saving}
            availableClassifications={availableClassifications}
          />
        )}
      </Modal>

      {/* Default Templates Modal */}
      <Modal
        open={showDefaultsModal}
        onOpenChange={setShowDefaultsModal}
        title="Import Default Template"
      >
        <div className="space-y-4">
          <p className="text-gray-600 dark:text-gray-400">
            Choose a default template to import. You can customize it after importing.
          </p>
          {defaultTemplates.map((dt) => (
            <div
              key={dt.id}
              className="p-4 border border-gray-200 dark:border-gray-700 rounded-lg hover:border-blue-500 cursor-pointer"
              onClick={() => handleCreateFromDefault(dt)}
            >
              <div className="flex items-center justify-between">
                <div>
                  <h4 className="font-medium text-gray-900 dark:text-gray-100">
                    {dt.template_name}
                  </h4>
                  <p className="text-sm text-gray-500">{dt.description}</p>
                </div>
                <span className="px-2 py-1 text-xs bg-blue-100 text-blue-700 dark:bg-blue-900 dark:text-blue-300 rounded">
                  {getEntityTypeDisplayName(dt.entity_type)}
                </span>
              </div>
              <p className="mt-2 text-xs text-gray-400">
                {dt.required_fields.length} fields defined
              </p>
            </div>
          ))}
          {defaultTemplates.length === 0 && (
            <p className="text-center text-gray-500 py-8">No default templates available</p>
          )}
        </div>
      </Modal>
      </div>
    </Layout>
  )
}

// Template Card Component
interface TemplateCardProps {
  template: EnrichmentTemplate
  onEdit: () => void
  onActivate: () => void
  onDelete: () => void
}

function TemplateCard({ template, onEdit, onActivate, onDelete }: TemplateCardProps) {
  const fieldCount = (template.required_fields?.length || 0) + (template.custom_fields?.length || 0)

  return (
    <div className="p-4 bg-white dark:bg-gray-800 border border-gray-200 dark:border-gray-700 rounded-lg">
      <div className="flex items-start justify-between">
        <div className="flex-1">
          <div className="flex items-center gap-2">
            <h3 className="font-medium text-gray-900 dark:text-gray-100">
              {template.template_name}
            </h3>
            <span className="px-2 py-0.5 text-xs bg-blue-100 text-blue-700 dark:bg-blue-900 dark:text-blue-300 rounded">
              {getEntityTypeDisplayName(template.entity_type)}
            </span>
            {template.is_active && (
              <span className="px-2 py-0.5 text-xs bg-green-100 text-green-700 dark:bg-green-900 dark:text-green-300 rounded">
                Active
              </span>
            )}
            {template.is_system && (
              <span className="px-2 py-0.5 text-xs bg-gray-100 text-gray-600 dark:bg-gray-700 dark:text-gray-400 rounded">
                System
              </span>
            )}
          </div>
          <p className="mt-1 text-sm text-gray-500">
            Version {template.template_version} • {fieldCount} fields
          </p>
          <p className="mt-2 text-xs text-gray-400">
            Created {new Date(template.created_at).toLocaleDateString()}
          </p>
        </div>
        <div className="flex items-center gap-2">
          {!template.is_active && (
            <Button variant="outline" size="sm" onClick={onActivate}>
              Activate
            </Button>
          )}
          <Button variant="ghost" size="sm" onClick={onEdit}>
            {template.is_system ? 'View' : 'Edit'}
          </Button>
          {!template.is_system && (
            <Button variant="ghost" size="sm" onClick={onDelete} className="text-red-500 hover:text-red-700">
              Delete
            </Button>
          )}
        </div>
      </div>
    </div>
  )
}

export default EnrichmentTemplatesPage
