// P9-040: ClassificationTab - Classification templates panel for Step 1 of Two-Step Enrichment
// Extracted from ClassificationTemplatesPage.tsx for use in EnrichmentConfigPanel

import { useState, useEffect } from 'react'
import { Button } from '@/components/ui/Button'
import { Modal } from '@/components/ui/Modal'
import { Skeleton } from '@/components/ui/Skeleton'
import { classificationTemplatesApi } from '@/services/api/classification-templates'
import { DetectionRulesBuilder } from '@/components/classification'
import { SelectiveJobProgressModal } from '@/components/enrichment'
import { useRunClassificationTemplate } from '@/hooks/useSelectiveEnrichment'
import { useProject } from '@/hooks/useProjects'
import type {
  ClassificationTemplate,
  ClassificationTemplateInfo,
  ClassificationNodeType,
  CreateClassificationTemplateRequest,
  UpdateClassificationTemplateRequest,
  DetectionRule,
} from '@/types/node-classification'
import {
  getClassificationNodeTypeLabel,
  getConfidenceColor,
  formatConfidence,
} from '@/types/node-classification'
import { Plus, Trash2, Eye, Edit, ToggleRight, Tag, Play } from 'lucide-react'

type TabType = 'all' | 'Class' | 'Method' | 'Module' | 'Function' | 'Interface' | 'Enum'

const NODE_TYPES: ClassificationNodeType[] = ['Class', 'Method', 'Module', 'Function', 'Interface', 'Enum']

interface ClassificationTabProps {
  projectId: string
  onHover: (classification: string | null) => void
  onDataChange: () => void
}

export function ClassificationTab({ projectId, onHover, onDataChange }: ClassificationTabProps) {
  const [templates, setTemplates] = useState<ClassificationTemplateInfo[]>([])
  const [loading, setLoading] = useState(true)
  const [error, setError] = useState<string | null>(null)
  const [activeTab, setActiveTab] = useState<TabType>('all')

  // Modal states
  const [showCreateModal, setShowCreateModal] = useState(false)
  const [showEditModal, setShowEditModal] = useState(false)
  const [showViewModal, setShowViewModal] = useState(false)
  const [editingTemplate, setEditingTemplate] = useState<ClassificationTemplate | null>(null)
  const [viewingTemplate, setViewingTemplate] = useState<ClassificationTemplate | null>(null)
  const [selectedNodeType, setSelectedNodeType] = useState<ClassificationNodeType>('Class')
  const [saving, setSaving] = useState(false)

  // Selective enrichment states
  const [activeJobId, setActiveJobId] = useState<string | null>(null)
  const [showJobModal, setShowJobModal] = useState(false)

  // Fetch project to check status
  const { data: projectData } = useProject(projectId)
  const isEnriched = projectData?.project?.status === 'enriched'

  // Run classification template mutation
  const runTemplateMutation = useRunClassificationTemplate()

  // Load templates
  useEffect(() => {
    loadTemplates()
  }, [projectId])

  const loadTemplates = async () => {
    setLoading(true)
    setError(null)
    try {
      const data = await classificationTemplatesApi.list(projectId)
      setTemplates(data)
    } catch (e) {
      setError('Failed to load classification templates')
      console.error(e)
    } finally {
      setLoading(false)
    }
  }

  const filteredTemplates = activeTab === 'all'
    ? templates
    : templates.filter(t => t.node_type === activeTab)

  const handleSaveTemplate = async (data: CreateClassificationTemplateRequest | UpdateClassificationTemplateRequest) => {
    setSaving(true)
    try {
      if (editingTemplate) {
        await classificationTemplatesApi.update(projectId, editingTemplate.id, data as UpdateClassificationTemplateRequest)
        setShowEditModal(false)
      } else {
        await classificationTemplatesApi.create(projectId, data as CreateClassificationTemplateRequest)
        setShowCreateModal(false)
      }
      setEditingTemplate(null)
      await loadTemplates()
      onDataChange()
    } catch (e) {
      console.error('Failed to save template:', e)
    } finally {
      setSaving(false)
    }
  }

  const handleDelete = async (template: ClassificationTemplateInfo) => {
    if (!confirm(`Delete classification template "${template.template_name}"?`)) return
    try {
      await classificationTemplatesApi.delete(projectId, template.id)
      await loadTemplates()
      onDataChange()
    } catch (e) {
      console.error('Failed to delete template:', e)
    }
  }

  const openEditModal = async (template: ClassificationTemplateInfo) => {
    try {
      const fullTemplate = await classificationTemplatesApi.getById(projectId, template.id)
      setEditingTemplate(fullTemplate)
      setShowEditModal(true)
    } catch (e) {
      console.error('Failed to load template details:', e)
    }
  }

  const openViewModal = async (template: ClassificationTemplateInfo) => {
    try {
      const fullTemplate = await classificationTemplatesApi.getById(projectId, template.id)
      setViewingTemplate(fullTemplate)
      setShowViewModal(true)
    } catch (e) {
      console.error('Failed to load template details:', e)
    }
  }

  const openCreateModal = (nodeType: ClassificationNodeType) => {
    setSelectedNodeType(nodeType)
    setShowCreateModal(true)
  }

  const handleRunTemplate = async (template: ClassificationTemplateInfo) => {
    try {
      const job = await runTemplateMutation.mutateAsync({
        projectId,
        templateId: template.id,
      })
      setActiveJobId(job.id)
      setShowJobModal(true)
    } catch (e) {
      console.error('Failed to run template:', e)
    }
  }

  return (
    <div className="space-y-4">
      {/* Header with Create button */}
      <div className="flex items-center justify-between">
        <div>
          <p className="text-sm text-gray-600 dark:text-gray-400">
            Configure Step 1: classify nodes before deep enrichment
          </p>
        </div>
        <Button onClick={() => openCreateModal('Class')} size="sm">
          <Plus className="h-4 w-4 mr-1" />
          Create
        </Button>
      </div>

      {/* Info Card */}
      <div className="p-3 bg-purple-50 dark:bg-purple-900/20 border border-purple-200 dark:border-purple-800 rounded-lg">
        <div className="flex items-start gap-2">
          <Tag className="h-4 w-4 text-purple-600 dark:text-purple-400 mt-0.5 flex-shrink-0" />
          <div>
            <h4 className="text-sm font-medium text-purple-900 dark:text-purple-100">Step 1: Classification</h4>
            <p className="text-xs text-purple-700 dark:text-purple-300 mt-1">
              Templates define how nodes are classified. Results are used in Step 2 to select enrichment templates.
            </p>
          </div>
        </div>
      </div>

      {/* Tabs */}
      <div className="border-b border-gray-200 dark:border-gray-700">
        <nav className="flex gap-3 overflow-x-auto -mb-px">
          {(['all', ...NODE_TYPES] as TabType[]).map((tab) => (
            <button
              key={tab}
              onClick={() => setActiveTab(tab)}
              className={`pb-2 px-1 text-xs font-medium border-b-2 transition-colors whitespace-nowrap ${
                activeTab === tab
                  ? 'border-purple-500 text-purple-600 dark:text-purple-400'
                  : 'border-transparent text-gray-500 hover:text-gray-700 dark:text-gray-400'
              }`}
            >
              {tab === 'all' ? 'All' : getClassificationNodeTypeLabel(tab)}
              {tab !== 'all' && (
                <span className="ml-1 px-1.5 py-0.5 text-xs bg-gray-100 dark:bg-gray-800 rounded-full">
                  {templates.filter(t => t.node_type === tab).length}
                </span>
              )}
            </button>
          ))}
        </nav>
      </div>

      {/* Content */}
      {loading ? (
        <div className="space-y-3">
          {[1, 2].map((i) => (
            <Skeleton key={i} className="h-20" />
          ))}
        </div>
      ) : error ? (
        <div className="text-center py-8 text-red-500 text-sm">{error}</div>
      ) : filteredTemplates.length === 0 ? (
        <div className="text-center py-8">
          <Tag className="h-10 w-10 text-gray-300 dark:text-gray-600 mx-auto mb-3" />
          <p className="text-sm text-gray-500 dark:text-gray-400 mb-3">
            No templates found. Create one to enable classification.
          </p>
          <Button onClick={() => openCreateModal('Class')} size="sm">
            <Plus className="h-4 w-4 mr-1" />
            Create Template
          </Button>
        </div>
      ) : (
        <div className="space-y-3">
          {filteredTemplates.map((template) => (
            <TemplateCard
              key={template.id}
              template={template}
              onView={() => openViewModal(template)}
              onEdit={() => openEditModal(template)}
              onDelete={() => handleDelete(template)}
              onRun={() => handleRunTemplate(template)}
              onHover={onHover}
              canRun={isEnriched}
              isRunning={runTemplateMutation.isPending}
            />
          ))}
        </div>
      )}

      {/* Create Modal */}
      <Modal
        open={showCreateModal}
        onOpenChange={setShowCreateModal}
        title="Create Classification Template"
        className="max-w-3xl w-[85vw]"
      >
        <ClassificationTemplateEditor
          nodeType={selectedNodeType}
          onSave={handleSaveTemplate}
          onCancel={() => setShowCreateModal(false)}
          isLoading={saving}
        />
      </Modal>

      {/* Edit Modal */}
      <Modal
        open={showEditModal}
        onOpenChange={(open) => {
          setShowEditModal(open)
          if (!open) setEditingTemplate(null)
        }}
        title="Edit Classification Template"
        className="max-w-3xl w-[85vw]"
      >
        {editingTemplate && (
          <ClassificationTemplateEditor
            template={editingTemplate}
            onSave={handleSaveTemplate}
            onCancel={() => {
              setShowEditModal(false)
              setEditingTemplate(null)
            }}
            isLoading={saving}
          />
        )}
      </Modal>

      {/* View Modal */}
      <Modal
        open={showViewModal}
        onOpenChange={(open) => {
          setShowViewModal(open)
          if (!open) setViewingTemplate(null)
        }}
        title="View Classification Template"
        className="max-w-3xl w-[85vw]"
      >
        {viewingTemplate && (
          <ClassificationTemplateViewer
            template={viewingTemplate}
            onClose={() => {
              setShowViewModal(false)
              setViewingTemplate(null)
            }}
          />
        )}
      </Modal>

      {/* Job Progress Modal */}
      <SelectiveJobProgressModal
        projectId={projectId}
        jobId={activeJobId}
        open={showJobModal}
        onOpenChange={setShowJobModal}
        onComplete={() => {
          setShowJobModal(false)
          setActiveJobId(null)
        }}
      />
    </div>
  )
}

// Template Card Component (compact design for sidebar)
interface TemplateCardProps {
  template: ClassificationTemplateInfo
  onView: () => void
  onEdit: () => void
  onDelete: () => void
  onRun: () => void
  onHover: (classification: string | null) => void
  canRun: boolean
  isRunning: boolean
}

function TemplateCard({ template, onView, onEdit, onDelete, onRun, onHover, canRun, isRunning }: TemplateCardProps) {
  return (
    <div
      className="p-3 bg-white dark:bg-gray-800 border border-gray-200 dark:border-gray-700 rounded-lg hover:border-purple-300 dark:hover:border-purple-700 transition-colors"
      onMouseEnter={() => {
        // Hover on classification values from this template
        if (template.classification_count > 0) {
          onHover(template.template_name) // Use template name as classification identifier
        }
      }}
      onMouseLeave={() => onHover(null)}
    >
      <div className="flex items-start justify-between gap-2">
        <div className="flex-1 min-w-0">
          <div className="flex items-center gap-2 flex-wrap">
            <h4 className="font-medium text-sm text-gray-900 dark:text-gray-100 truncate">
              {template.template_name}
            </h4>
            <span className="px-1.5 py-0.5 text-xs bg-purple-100 text-purple-700 dark:bg-purple-900 dark:text-purple-300 rounded flex-shrink-0">
              {getClassificationNodeTypeLabel(template.node_type)}
            </span>
            {template.is_active && (
              <span className="px-1.5 py-0.5 text-xs bg-green-100 text-green-700 dark:bg-green-900 dark:text-green-300 rounded flex-shrink-0">
                Active
              </span>
            )}
          </div>
          <div className="mt-1.5 flex items-center gap-3 text-xs text-gray-500">
            <span className="flex items-center gap-1">
              <Tag className="h-3 w-3" />
              {template.classification_count}
            </span>
            <span className="flex items-center gap-1">
              <ToggleRight className="h-3 w-3" />
              {template.detection_rule_count} rules
            </span>
          </div>
        </div>
        <div className="flex items-center gap-1 flex-shrink-0">
          {canRun && (
            <button
              onClick={onRun}
              disabled={isRunning}
              className="p-1 text-green-500 hover:text-green-700 disabled:opacity-50"
              title="Run classification"
            >
              <Play className="h-3.5 w-3.5" />
            </button>
          )}
          <button onClick={onView} className="p-1 text-gray-500 hover:text-blue-600" title="View">
            <Eye className="h-3.5 w-3.5" />
          </button>
          <button onClick={onEdit} className="p-1 text-gray-500 hover:text-blue-600" title="Edit">
            <Edit className="h-3.5 w-3.5" />
          </button>
          <button onClick={onDelete} className="p-1 text-gray-500 hover:text-red-600" title="Delete">
            <Trash2 className="h-3.5 w-3.5" />
          </button>
        </div>
      </div>
    </div>
  )
}

// Classification Template Editor Component
interface ClassificationTemplateEditorProps {
  template?: ClassificationTemplate
  nodeType?: ClassificationNodeType
  onSave: (data: CreateClassificationTemplateRequest | UpdateClassificationTemplateRequest) => void
  onCancel: () => void
  isLoading: boolean
}

// Validate prompt template has proper JSON format instructions
function validatePromptFormat(prompt: string): { valid: boolean; warnings: string[] } {
  const warnings: string[] = []
  const promptLower = prompt.toLowerCase()

  // Check if prompt mentions JSON response format
  const hasJsonInstruction =
    promptLower.includes('json') ||
    promptLower.includes('respond with') ||
    promptLower.includes('return')

  // Check if prompt has classifications array format
  const hasClassificationsArray =
    promptLower.includes('"classifications"') ||
    promptLower.includes('classifications":') ||
    promptLower.includes('["<value') ||
    promptLower.includes('["value')

  // Check for old singular format (potential issue)
  const hasSingularFormat =
    promptLower.includes('"classification":') &&
    !promptLower.includes('"classifications":')

  if (hasSingularFormat) {
    warnings.push('Prompt uses singular "classification" format. Consider updating to "classifications" array format: {"classifications": ["value1", "value2"], ...}')
  }

  if (!hasJsonInstruction) {
    warnings.push('Prompt does not mention JSON response format. The system will auto-inject format instructions, but explicit instructions are recommended.')
  }

  if (!hasClassificationsArray && hasJsonInstruction) {
    warnings.push('Prompt mentions JSON but may not specify the correct array format. Ensure LLM knows to return: {"classifications": [...], "confidence": X, "reason": "..."}')
  }

  return { valid: warnings.length === 0, warnings }
}

function ClassificationTemplateEditor({
  template,
  nodeType = 'Class',
  onSave,
  onCancel,
  isLoading,
}: ClassificationTemplateEditorProps) {
  const [formData, setFormData] = useState<{
    node_type: ClassificationNodeType
    template_name: string
    classification_values: string[]
    detection_rules: DetectionRule[]
    prompt_template: string
    is_active: boolean
  }>({
    node_type: template?.node_type as ClassificationNodeType || nodeType,
    template_name: template?.template_name || '',
    classification_values: template?.classification_values || [],
    detection_rules: template?.detection_rules || [],
    prompt_template: template?.prompt_template || getDefaultPromptTemplate(nodeType),
    is_active: template?.is_active ?? true,
  })

  const [newClassification, setNewClassification] = useState('')
  const [validationWarnings, setValidationWarnings] = useState<string[]>([])
  const [validationErrors, setValidationErrors] = useState<string[]>([])

  // Validate prompt template when it changes
  useEffect(() => {
    const { warnings } = validatePromptFormat(formData.prompt_template)
    setValidationWarnings(warnings)
  }, [formData.prompt_template])

  // Validate form for errors (blocking issues)
  useEffect(() => {
    const errors: string[] = []
    if (formData.classification_values.length === 0) {
      errors.push('At least one classification value is required')
    }
    if (!formData.template_name.trim()) {
      errors.push('Template name is required')
    }
    if (!formData.prompt_template.trim()) {
      errors.push('Prompt template is required')
    }
    setValidationErrors(errors)
  }, [formData.classification_values, formData.template_name, formData.prompt_template])

  const handleAddClassification = () => {
    if (newClassification.trim() && !formData.classification_values.includes(newClassification.trim())) {
      setFormData(prev => ({
        ...prev,
        classification_values: [...prev.classification_values, newClassification.trim()],
      }))
      setNewClassification('')
    }
  }

  const handleRemoveClassification = (value: string) => {
    setFormData(prev => ({
      ...prev,
      classification_values: prev.classification_values.filter(v => v !== value),
    }))
  }

  const handleSubmit = (e: React.FormEvent) => {
    e.preventDefault()
    onSave(formData)
  }

  return (
    <form onSubmit={handleSubmit} className="space-y-4 max-h-[70vh] overflow-y-auto px-1">
      {/* Basic Info */}
      <div className="grid grid-cols-2 gap-3">
        <div>
          <label className="block text-xs font-medium text-gray-700 dark:text-gray-300 mb-1">
            Template Name
          </label>
          <input
            type="text"
            value={formData.template_name}
            onChange={(e) => setFormData(prev => ({ ...prev, template_name: e.target.value }))}
            className="w-full px-2 py-1.5 text-sm border border-gray-300 dark:border-gray-600 rounded-md bg-white dark:bg-gray-800 text-gray-900 dark:text-gray-100"
            placeholder="e.g., Java Class Classifier"
            required
          />
        </div>
        <div>
          <label className="block text-xs font-medium text-gray-700 dark:text-gray-300 mb-1">
            Node Type
          </label>
          <select
            value={formData.node_type}
            onChange={(e) => setFormData(prev => ({ ...prev, node_type: e.target.value as ClassificationNodeType }))}
            className="w-full px-2 py-1.5 text-sm border border-gray-300 dark:border-gray-600 rounded-md bg-white dark:bg-gray-800 text-gray-900 dark:text-gray-100"
            disabled={!!template}
          >
            {NODE_TYPES.map((type) => (
              <option key={type} value={type}>
                {getClassificationNodeTypeLabel(type)}
              </option>
            ))}
          </select>
        </div>
      </div>

      {/* Classification Values */}
      <div>
        <label className="block text-xs font-medium text-gray-700 dark:text-gray-300 mb-1">
          Classification Values
        </label>
        <p className="text-xs text-gray-500 mb-2">
          Define the possible classifications (e.g., Entity, DTO, Service)
        </p>
        <div className="flex flex-wrap gap-1.5 mb-2">
          {formData.classification_values.map((value) => (
            <span
              key={value}
              className="inline-flex items-center gap-1 px-2 py-0.5 bg-purple-100 text-purple-700 dark:bg-purple-900 dark:text-purple-300 rounded-md text-xs"
            >
              {value}
              <button
                type="button"
                onClick={() => handleRemoveClassification(value)}
                className="hover:text-purple-900 dark:hover:text-purple-100"
              >
                ×
              </button>
            </span>
          ))}
        </div>
        <div className="flex gap-2">
          <input
            type="text"
            value={newClassification}
            onChange={(e) => setNewClassification(e.target.value)}
            onKeyPress={(e) => {
              if (e.key === 'Enter') {
                e.preventDefault()
                handleAddClassification()
              }
            }}
            className="flex-1 px-2 py-1.5 text-sm border border-gray-300 dark:border-gray-600 rounded-md bg-white dark:bg-gray-800 text-gray-900 dark:text-gray-100"
            placeholder="Add value..."
          />
          <Button type="button" variant="outline" size="sm" onClick={handleAddClassification}>
            Add
          </Button>
        </div>
      </div>

      {/* Detection Rules */}
      <div className="border-t border-gray-200 dark:border-gray-700 pt-3">
        <DetectionRulesBuilder
          rules={formData.detection_rules}
          classificationValues={formData.classification_values}
          onChange={(rules) => setFormData(prev => ({ ...prev, detection_rules: rules }))}
        />
      </div>

      {/* Prompt Template */}
      <div>
        <label className="block text-xs font-medium text-gray-700 dark:text-gray-300 mb-1">
          Prompt Template
        </label>
        <textarea
          value={formData.prompt_template}
          onChange={(e) => setFormData(prev => ({ ...prev, prompt_template: e.target.value }))}
          className={`w-full px-2 py-1.5 text-xs border rounded-md bg-white dark:bg-gray-800 text-gray-900 dark:text-gray-100 font-mono ${
            validationWarnings.length > 0
              ? 'border-amber-400 dark:border-amber-600'
              : 'border-gray-300 dark:border-gray-600'
          }`}
          rows={8}
          placeholder="Enter classification prompt..."
        />

        {/* Validation Warnings */}
        {validationWarnings.length > 0 && (
          <div className="mt-2 p-2 bg-amber-50 dark:bg-amber-900/20 border border-amber-200 dark:border-amber-800 rounded-md">
            <p className="text-xs font-medium text-amber-800 dark:text-amber-200 mb-1">Warnings:</p>
            <ul className="text-xs text-amber-700 dark:text-amber-300 list-disc list-inside space-y-0.5">
              {validationWarnings.map((warning, i) => (
                <li key={i}>{warning}</li>
              ))}
            </ul>
          </div>
        )}
      </div>

      {/* Active Toggle */}
      <div className="flex items-center gap-2">
        <input
          type="checkbox"
          id="is_active"
          checked={formData.is_active}
          onChange={(e) => setFormData(prev => ({ ...prev, is_active: e.target.checked }))}
          className="h-3.5 w-3.5 text-purple-600 border-gray-300 rounded"
        />
        <label htmlFor="is_active" className="text-xs text-gray-700 dark:text-gray-300">
          Active (use this template for classification)
        </label>
      </div>

      {/* Validation Errors */}
      {validationErrors.length > 0 && (
        <div className="p-2 bg-red-50 dark:bg-red-900/20 border border-red-200 dark:border-red-800 rounded-md">
          <p className="text-xs font-medium text-red-800 dark:text-red-200 mb-1">Please fix:</p>
          <ul className="text-xs text-red-700 dark:text-red-300 list-disc list-inside space-y-0.5">
            {validationErrors.map((error, i) => (
              <li key={i}>{error}</li>
            ))}
          </ul>
        </div>
      )}

      {/* Actions */}
      <div className="flex justify-end gap-2 pt-3 border-t border-gray-200 dark:border-gray-700">
        <Button type="button" variant="outline" size="sm" onClick={onCancel}>
          Cancel
        </Button>
        <Button
          type="submit"
          size="sm"
          disabled={isLoading || validationErrors.length > 0}
          title={validationErrors.length > 0 ? validationErrors.join(', ') : undefined}
        >
          {isLoading ? 'Saving...' : template ? 'Update' : 'Create'}
        </Button>
      </div>
    </form>
  )
}

// Template Viewer Component
interface ClassificationTemplateViewerProps {
  template: ClassificationTemplate
  onClose: () => void
}

function ClassificationTemplateViewer({ template, onClose }: ClassificationTemplateViewerProps) {
  return (
    <div className="space-y-4 max-h-[70vh] overflow-y-auto px-1">
      {/* Basic Info */}
      <div className="grid grid-cols-2 gap-3">
        <div>
          <label className="block text-xs font-medium text-gray-500 dark:text-gray-400">
            Template Name
          </label>
          <p className="text-sm text-gray-900 dark:text-gray-100">{template.template_name}</p>
        </div>
        <div>
          <label className="block text-xs font-medium text-gray-500 dark:text-gray-400">
            Node Type
          </label>
          <p className="text-sm text-gray-900 dark:text-gray-100">
            {getClassificationNodeTypeLabel(template.node_type)}
          </p>
        </div>
      </div>

      {/* Status */}
      <div>
        <label className="block text-xs font-medium text-gray-500 dark:text-gray-400 mb-1">
          Status
        </label>
        <span className={`px-2 py-0.5 text-xs rounded ${
          template.is_active
            ? 'bg-green-100 text-green-700 dark:bg-green-900 dark:text-green-300'
            : 'bg-gray-100 text-gray-600 dark:bg-gray-700 dark:text-gray-400'
        }`}>
          {template.is_active ? 'Active' : 'Inactive'}
        </span>
      </div>

      {/* Classification Values */}
      <div>
        <label className="block text-xs font-medium text-gray-500 dark:text-gray-400 mb-2">
          Classification Values ({template.classification_values.length})
        </label>
        <div className="flex flex-wrap gap-1.5">
          {template.classification_values.map((value) => (
            <span
              key={value}
              className="px-2 py-0.5 bg-purple-100 text-purple-700 dark:bg-purple-900 dark:text-purple-300 rounded-md text-xs"
            >
              {value}
            </span>
          ))}
        </div>
      </div>

      {/* Detection Rules */}
      {template.detection_rules && template.detection_rules.length > 0 && (
        <div>
          <label className="block text-xs font-medium text-gray-500 dark:text-gray-400 mb-2">
            Detection Rules ({template.detection_rules.length})
          </label>
          <div className="space-y-2">
            {template.detection_rules.map((rule, index) => (
              <div
                key={index}
                className="p-2 bg-gray-50 dark:bg-gray-900 border border-gray-200 dark:border-gray-700 rounded-md"
              >
                <div className="flex items-center justify-between mb-1">
                  <span className="font-medium text-xs text-gray-900 dark:text-gray-100">
                    {rule.classification}
                  </span>
                  <span className={`px-1.5 py-0.5 text-xs rounded ${getConfidenceColor(rule.confidence)}`}>
                    {formatConfidence(rule.confidence)}
                  </span>
                </div>
                <div className="text-xs text-gray-500 space-y-0.5">
                  {rule.conditions.markers && rule.conditions.markers.length > 0 && (
                    <p>Markers: {rule.conditions.markers.join(', ')}</p>
                  )}
                  {rule.conditions.name_patterns && rule.conditions.name_patterns.length > 0 && (
                    <p>Names: {rule.conditions.name_patterns.join(', ')}</p>
                  )}
                  {rule.conditions.extends_classes && rule.conditions.extends_classes.length > 0 && (
                    <p>Extends: {rule.conditions.extends_classes.join(', ')}</p>
                  )}
                  {rule.conditions.implements_interfaces && rule.conditions.implements_interfaces.length > 0 && (
                    <p>Implements: {rule.conditions.implements_interfaces.join(', ')}</p>
                  )}
                </div>
              </div>
            ))}
          </div>
        </div>
      )}

      {/* Prompt Template */}
      <div>
        <label className="block text-xs font-medium text-gray-500 dark:text-gray-400 mb-1">
          Prompt Template
        </label>
        <pre className="p-2 bg-gray-50 dark:bg-gray-900 border border-gray-200 dark:border-gray-700 rounded-md overflow-x-auto text-xs text-gray-700 dark:text-gray-300 whitespace-pre-wrap">
          {template.prompt_template}
        </pre>
      </div>

      {/* Close Button */}
      <div className="flex justify-end pt-3 border-t border-gray-200 dark:border-gray-700">
        <Button size="sm" onClick={onClose}>Close</Button>
      </div>
    </div>
  )
}

// Helper: Default prompt template
function getDefaultPromptTemplate(nodeType: ClassificationNodeType): string {
  if (nodeType === 'Method' || nodeType === 'Function') {
    return `Classify the following {{node_type}} from a software project.

## PROJECT CONTEXT
- **Technology Stack**: {{tech_stack}}
- **Business Domains**: {{business_domains}}

## CODE ELEMENT TO CLASSIFY
- **Name**: {{name}}
- **Qualified Name**: {{qualified_name}}
- **Markers**: {{markers}}

### Source Code:
\`\`\`
{{source_code}}
\`\`\`

## CLASSIFICATION TASK
Based on the technology stack and code patterns, classify this {{node_type}} into ONE OR MORE of these categories:
{{classification_values}}

Respond with JSON: {"classifications": ["<value1>", "<value2>", ...], "confidence": <0.0-1.0>, "reason": "<explanation>"}`
  }

  return `Classify the following {{node_type}} from a software project.

## PROJECT CONTEXT
- **Technology Stack**: {{tech_stack}}
- **Business Domains**: {{business_domains}}
- **System Overview**: {{system_overview}}

## CODE ELEMENT TO CLASSIFY
- **Name**: {{name}}
- **Qualified Name**: {{qualified_name}}
- **File Path**: {{file_path}}
- **Package**: {{package}}
- **Markers**: {{markers}}
- **Extends**: {{extends}}
- **Implements**: {{implements}}

### Source Code:
\`\`\`
{{source_code}}
\`\`\`

## CLASSIFICATION TASK
Based on the technology stack and code patterns, classify this {{node_type}} into ONE OR MORE of these categories:
{{classification_values}}

Respond with JSON: {"classifications": ["<value1>", "<value2>", ...], "confidence": <0.0-1.0>, "reason": "<explanation>"}`
}
