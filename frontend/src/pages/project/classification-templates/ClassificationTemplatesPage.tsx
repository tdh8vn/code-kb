// P9-040: ClassificationTemplatesPage - Manage classification templates for Step 1 of Two-Step Enrichment
import { useState, useEffect } from 'react'
import { useParams, Link } from 'react-router-dom'
import { Layout } from '@/components/layout'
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
import { ArrowLeft, Plus, Trash2, Eye, Edit, ToggleRight, Tag, Layers, Play } from 'lucide-react'

type TabType = 'all' | 'Class' | 'Method' | 'Module' | 'Function' | 'Interface' | 'Enum'

const NODE_TYPES: ClassificationNodeType[] = ['Class', 'Method', 'Module', 'Function', 'Interface', 'Enum']

export function ClassificationTemplatesPage() {
  const { id: projectId } = useParams<{ id: string }>()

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
  const { data: projectData } = useProject(projectId!)
  const isEnriched = projectData?.project?.status === 'enriched'

  // Run classification template mutation
  const runTemplateMutation = useRunClassificationTemplate()

  // Load templates
  useEffect(() => {
    loadTemplates()
  }, [projectId])

  const loadTemplates = async () => {
    if (!projectId) return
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
    if (!projectId) return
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
    } catch (e) {
      console.error('Failed to save template:', e)
    } finally {
      setSaving(false)
    }
  }

  const handleDelete = async (template: ClassificationTemplateInfo) => {
    if (!projectId) return
    if (!confirm(`Delete classification template "${template.template_name}"?`)) return
    try {
      await classificationTemplatesApi.delete(projectId, template.id)
      await loadTemplates()
    } catch (e) {
      console.error('Failed to delete template:', e)
    }
  }

  const openEditModal = async (template: ClassificationTemplateInfo) => {
    if (!projectId) return
    try {
      const fullTemplate = await classificationTemplatesApi.getById(projectId, template.id)
      setEditingTemplate(fullTemplate)
      setShowEditModal(true)
    } catch (e) {
      console.error('Failed to load template details:', e)
    }
  }

  const openViewModal = async (template: ClassificationTemplateInfo) => {
    if (!projectId) return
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
    if (!projectId) return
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
              Classification Templates
            </h1>
            <p className="text-gray-600 dark:text-gray-400 mt-1">
              Configure Step 1 of Two-Step Enrichment: classify nodes before deep enrichment
            </p>
          </div>
          <div className="flex gap-2">
            <Button onClick={() => openCreateModal('Class')}>
              <Plus className="h-4 w-4 mr-1" />
              Create Template
            </Button>
          </div>
        </div>

        {/* Info Card */}
        <div className="mb-6 p-4 bg-blue-50 dark:bg-blue-900/20 border border-blue-200 dark:border-blue-800 rounded-lg">
          <div className="flex items-start gap-3">
            <Layers className="h-5 w-5 text-blue-600 dark:text-blue-400 mt-0.5" />
            <div>
              <h3 className="font-medium text-blue-900 dark:text-blue-100">Two-Step Enrichment</h3>
              <p className="text-sm text-blue-700 dark:text-blue-300 mt-1">
                Classification templates define how nodes are classified in Step 1. Based on the classification result,
                the system selects the appropriate enrichment template for Step 2 (Deep Enrichment).
              </p>
            </div>
          </div>
        </div>

        {/* Tabs */}
        <div className="border-b border-gray-200 dark:border-gray-700 mb-6">
          <nav className="flex gap-4 overflow-x-auto">
            {(['all', ...NODE_TYPES] as TabType[]).map((tab) => (
              <button
                key={tab}
                onClick={() => setActiveTab(tab)}
                className={`pb-3 px-1 text-sm font-medium border-b-2 transition-colors whitespace-nowrap ${
                  activeTab === tab
                    ? 'border-blue-500 text-blue-600 dark:text-blue-400'
                    : 'border-transparent text-gray-500 hover:text-gray-700 dark:text-gray-400'
                }`}
              >
                {tab === 'all' ? 'All Templates' : getClassificationNodeTypeLabel(tab)}
                {tab !== 'all' && (
                  <span className="ml-2 px-2 py-0.5 text-xs bg-gray-100 dark:bg-gray-800 rounded-full">
                    {templates.filter(t => t.node_type === tab).length}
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
            <Tag className="h-12 w-12 text-gray-300 dark:text-gray-600 mx-auto mb-4" />
            <p className="text-gray-500 dark:text-gray-400 mb-4">
              No classification templates found. Create one to enable Step 1 classification.
            </p>
            <Button onClick={() => openCreateModal('Class')}>
              <Plus className="h-4 w-4 mr-1" />
              Create Classification Template
            </Button>
          </div>
        ) : (
          <div className="space-y-4">
            {filteredTemplates.map((template) => (
              <TemplateCard
                key={template.id}
                template={template}
                onView={() => openViewModal(template)}
                onEdit={() => openEditModal(template)}
                onDelete={() => handleDelete(template)}
                onRun={() => handleRunTemplate(template)}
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
          className="max-w-4xl w-[90vw]"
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
          className="max-w-4xl w-[90vw]"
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
          className="max-w-4xl w-[90vw]"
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
          projectId={projectId!}
          jobId={activeJobId}
          open={showJobModal}
          onOpenChange={setShowJobModal}
          onComplete={() => {
            setShowJobModal(false)
            setActiveJobId(null)
          }}
        />
      </div>
    </Layout>
  )
}

// Template Card Component
interface TemplateCardProps {
  template: ClassificationTemplateInfo
  onView: () => void
  onEdit: () => void
  onDelete: () => void
  onRun: () => void
  canRun: boolean
  isRunning: boolean
}

function TemplateCard({ template, onView, onEdit, onDelete, onRun, canRun, isRunning }: TemplateCardProps) {
  return (
    <div className="p-4 bg-white dark:bg-gray-800 border border-gray-200 dark:border-gray-700 rounded-lg">
      <div className="flex items-start justify-between">
        <div className="flex-1">
          <div className="flex items-center gap-2">
            <h3 className="font-medium text-gray-900 dark:text-gray-100">
              {template.template_name}
            </h3>
            <span className="px-2 py-0.5 text-xs bg-purple-100 text-purple-700 dark:bg-purple-900 dark:text-purple-300 rounded">
              {getClassificationNodeTypeLabel(template.node_type)}
            </span>
            {template.is_active && (
              <span className="px-2 py-0.5 text-xs bg-green-100 text-green-700 dark:bg-green-900 dark:text-green-300 rounded">
                Active
              </span>
            )}
          </div>
          <div className="mt-2 flex items-center gap-4 text-sm text-gray-500">
            <span className="flex items-center gap-1">
              <Tag className="h-3.5 w-3.5" />
              {template.classification_count} classifications
            </span>
            <span className="flex items-center gap-1">
              <ToggleRight className="h-3.5 w-3.5" />
              {template.detection_rule_count} detection rules
            </span>
          </div>
          <p className="mt-2 text-xs text-gray-400">
            Created {new Date(template.created_at).toLocaleDateString()}
          </p>
        </div>
        <div className="flex items-center gap-2">
          {canRun && (
            <Button
              variant="outline"
              size="sm"
              onClick={onRun}
              disabled={isRunning}
              className="text-green-600 hover:text-green-700 border-green-200 hover:bg-green-50"
              title="Run this classification template on matching entities"
            >
              <Play className="h-4 w-4 mr-1" />
              Run
            </Button>
          )}
          <Button variant="ghost" size="sm" onClick={onView}>
            <Eye className="h-4 w-4" />
          </Button>
          <Button variant="ghost" size="sm" onClick={onEdit}>
            <Edit className="h-4 w-4" />
          </Button>
          <Button variant="ghost" size="sm" onClick={onDelete} className="text-red-500 hover:text-red-700">
            <Trash2 className="h-4 w-4" />
          </Button>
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
    <form onSubmit={handleSubmit} className="space-y-6">
      {/* Basic Info */}
      <div className="grid grid-cols-2 gap-4">
        <div>
          <label className="block text-sm font-medium text-gray-700 dark:text-gray-300 mb-1">
            Template Name
          </label>
          <input
            type="text"
            value={formData.template_name}
            onChange={(e) => setFormData(prev => ({ ...prev, template_name: e.target.value }))}
            className="w-full px-3 py-2 border border-gray-300 dark:border-gray-600 rounded-md bg-white dark:bg-gray-800 text-gray-900 dark:text-gray-100"
            placeholder="e.g., Java Class Classifier"
            required
          />
        </div>
        <div>
          <label className="block text-sm font-medium text-gray-700 dark:text-gray-300 mb-1">
            Node Type
          </label>
          <select
            value={formData.node_type}
            onChange={(e) => setFormData(prev => ({ ...prev, node_type: e.target.value as ClassificationNodeType }))}
            className="w-full px-3 py-2 border border-gray-300 dark:border-gray-600 rounded-md bg-white dark:bg-gray-800 text-gray-900 dark:text-gray-100"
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
        <label className="block text-sm font-medium text-gray-700 dark:text-gray-300 mb-1">
          Classification Values
        </label>
        <p className="text-xs text-gray-500 mb-2">
          Define the possible classifications for this node type (e.g., Entity, DTO, Service)
        </p>
        <div className="flex flex-wrap gap-2 mb-2">
          {formData.classification_values.map((value) => (
            <span
              key={value}
              className="inline-flex items-center gap-1 px-2 py-1 bg-purple-100 text-purple-700 dark:bg-purple-900 dark:text-purple-300 rounded-md text-sm"
            >
              {value}
              <button
                type="button"
                onClick={() => handleRemoveClassification(value)}
                className="hover:text-purple-900 dark:hover:text-purple-100"
              >
                x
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
            className="flex-1 px-3 py-2 border border-gray-300 dark:border-gray-600 rounded-md bg-white dark:bg-gray-800 text-gray-900 dark:text-gray-100"
            placeholder="Add classification value..."
          />
          <Button type="button" variant="outline" onClick={handleAddClassification}>
            Add
          </Button>
        </div>
      </div>

      {/* Detection Rules */}
      <div className="border-t border-gray-200 dark:border-gray-700 pt-4">
        <DetectionRulesBuilder
          rules={formData.detection_rules}
          classificationValues={formData.classification_values}
          onChange={(rules) => setFormData(prev => ({ ...prev, detection_rules: rules }))}
        />
      </div>

      {/* LLM Response Format Info */}
      <div className="p-4 bg-amber-50 dark:bg-amber-900/20 border border-amber-200 dark:border-amber-800 rounded-lg">
        <h4 className="font-medium text-amber-900 dark:text-amber-100 mb-2">
          Required LLM Response Format
        </h4>
        <p className="text-sm text-amber-700 dark:text-amber-300 mb-3">
          Your prompt must instruct the LLM to return a JSON response in this exact format:
        </p>
        <pre className="p-3 bg-amber-100 dark:bg-amber-900/40 rounded-md text-xs font-mono text-amber-900 dark:text-amber-100 overflow-x-auto">
{`{
  "classifications": ["Entity", "Auditable"],  // Array of 1+ values from your classification_values
  "confidence": 0.95,                          // Number between 0.0 and 1.0
  "reason": "Has @Entity annotation..."        // Brief explanation
}`}
        </pre>
        <div className="mt-3 text-xs text-amber-600 dark:text-amber-400 space-y-1">
          <p><strong>Important:</strong></p>
          <ul className="list-disc list-inside space-y-1 ml-2">
            <li><code className="bg-amber-100 dark:bg-amber-900/40 px-1 rounded">classifications</code> must be an <strong>array</strong> (even for single value: <code>["Entity"]</code>)</li>
            <li>Values must match exactly from your Classification Values list above</li>
            <li>If uncertain, LLM should return <code>["Unknown"]</code></li>
            <li>If your prompt doesn't include format instructions, the system will auto-inject them</li>
          </ul>
        </div>
      </div>

      {/* Prompt Template */}
      <div>
        <label className="block text-sm font-medium text-gray-700 dark:text-gray-300 mb-1">
          Prompt Template
        </label>
        <div className="mb-3 p-3 bg-gray-50 dark:bg-gray-900 border border-gray-200 dark:border-gray-700 rounded-md">
          <p className="text-xs text-gray-600 dark:text-gray-400 font-medium mb-2">
            Available Placeholders:
          </p>
          <div className="grid grid-cols-2 gap-x-4 gap-y-1 text-xs">
            <div>
              <span className="font-mono text-purple-600 dark:text-purple-400">{'{{node_type}}'}</span>
              <span className="text-gray-500 ml-1">- Class, Method, etc.</span>
            </div>
            <div>
              <span className="font-mono text-purple-600 dark:text-purple-400">{'{{name}}'}</span>
              <span className="text-gray-500 ml-1">- Element name</span>
            </div>
            <div>
              <span className="font-mono text-purple-600 dark:text-purple-400">{'{{qualified_name}}'}</span>
              <span className="text-gray-500 ml-1">- Full qualified name</span>
            </div>
            <div>
              <span className="font-mono text-purple-600 dark:text-purple-400">{'{{file_path}}'}</span>
              <span className="text-gray-500 ml-1">- File path</span>
            </div>
            <div>
              <span className="font-mono text-purple-600 dark:text-purple-400">{'{{source_code}}'}</span>
              <span className="text-gray-500 ml-1">- Source code</span>
            </div>
            <div>
              <span className="font-mono text-purple-600 dark:text-purple-400">{'{{markers}}'}</span>
              <span className="text-gray-500 ml-1">- Markers (annotations/decorators/attributes)</span>
            </div>
            <div>
              <span className="font-mono text-purple-600 dark:text-purple-400">{'{{extends}}'}</span>
              <span className="text-gray-500 ml-1">- Parent class</span>
            </div>
            <div>
              <span className="font-mono text-purple-600 dark:text-purple-400">{'{{implements}}'}</span>
              <span className="text-gray-500 ml-1">- Implemented interfaces</span>
            </div>
            <div>
              <span className="font-mono text-purple-600 dark:text-purple-400">{'{{package}}'}</span>
              <span className="text-gray-500 ml-1">- Package/module</span>
            </div>
            <div>
              <span className="font-mono text-purple-600 dark:text-purple-400">{'{{classification_values}}'}</span>
              <span className="text-gray-500 ml-1">- Valid classifications</span>
            </div>
          </div>
          <p className="text-xs text-gray-600 dark:text-gray-400 font-medium mt-3 mb-2">
            Project Context (auto-injected from Project Config):
          </p>
          <div className="grid grid-cols-2 gap-x-4 gap-y-1 text-xs">
            <div>
              <span className="font-mono text-blue-600 dark:text-blue-400">{'{{tech_stack}}'}</span>
              <span className="text-gray-500 ml-1">- Technologies used</span>
            </div>
            <div>
              <span className="font-mono text-blue-600 dark:text-blue-400">{'{{business_domains}}'}</span>
              <span className="text-gray-500 ml-1">- Business domains</span>
            </div>
            <div className="col-span-2">
              <span className="font-mono text-blue-600 dark:text-blue-400">{'{{system_overview}}'}</span>
              <span className="text-gray-500 ml-1">- System description from project config</span>
            </div>
          </div>
        </div>
        <textarea
          value={formData.prompt_template}
          onChange={(e) => setFormData(prev => ({ ...prev, prompt_template: e.target.value }))}
          className={`w-full px-3 py-2 border rounded-md bg-white dark:bg-gray-800 text-gray-900 dark:text-gray-100 font-mono text-sm ${
            validationWarnings.length > 0
              ? 'border-amber-400 dark:border-amber-600'
              : 'border-gray-300 dark:border-gray-600'
          }`}
          rows={12}
          placeholder="Enter classification prompt..."
        />

        {/* Validation Warnings for Prompt */}
        {validationWarnings.length > 0 && (
          <div className="mt-2 p-3 bg-amber-50 dark:bg-amber-900/20 border border-amber-200 dark:border-amber-800 rounded-md">
            <p className="text-sm font-medium text-amber-800 dark:text-amber-200 mb-1">Warnings:</p>
            <ul className="text-xs text-amber-700 dark:text-amber-300 list-disc list-inside space-y-1">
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
          className="h-4 w-4 text-blue-600 border-gray-300 rounded"
        />
        <label htmlFor="is_active" className="text-sm text-gray-700 dark:text-gray-300">
          Active (use this template for classification)
        </label>
      </div>

      {/* Validation Errors */}
      {validationErrors.length > 0 && (
        <div className="p-3 bg-red-50 dark:bg-red-900/20 border border-red-200 dark:border-red-800 rounded-md">
          <p className="text-sm font-medium text-red-800 dark:text-red-200 mb-1">Please fix the following errors:</p>
          <ul className="text-xs text-red-700 dark:text-red-300 list-disc list-inside space-y-1">
            {validationErrors.map((error, i) => (
              <li key={i}>{error}</li>
            ))}
          </ul>
        </div>
      )}

      {/* Actions */}
      <div className="flex justify-end gap-2 pt-4 border-t border-gray-200 dark:border-gray-700">
        <Button type="button" variant="outline" onClick={onCancel}>
          Cancel
        </Button>
        <Button
          type="submit"
          disabled={isLoading || validationErrors.length > 0}
          title={validationErrors.length > 0 ? validationErrors.join(', ') : undefined}
        >
          {isLoading ? 'Saving...' : template ? 'Update Template' : 'Create Template'}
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
    <div className="space-y-6">
      {/* Basic Info */}
      <div className="grid grid-cols-2 gap-4">
        <div>
          <label className="block text-sm font-medium text-gray-500 dark:text-gray-400">
            Template Name
          </label>
          <p className="text-gray-900 dark:text-gray-100">{template.template_name}</p>
        </div>
        <div>
          <label className="block text-sm font-medium text-gray-500 dark:text-gray-400">
            Node Type
          </label>
          <p className="text-gray-900 dark:text-gray-100">
            {getClassificationNodeTypeLabel(template.node_type)}
          </p>
        </div>
      </div>

      {/* Status */}
      <div>
        <label className="block text-sm font-medium text-gray-500 dark:text-gray-400 mb-1">
          Status
        </label>
        <span className={`px-2 py-1 text-xs rounded ${
          template.is_active
            ? 'bg-green-100 text-green-700 dark:bg-green-900 dark:text-green-300'
            : 'bg-gray-100 text-gray-600 dark:bg-gray-700 dark:text-gray-400'
        }`}>
          {template.is_active ? 'Active' : 'Inactive'}
        </span>
      </div>

      {/* Classification Values */}
      <div>
        <label className="block text-sm font-medium text-gray-500 dark:text-gray-400 mb-2">
          Classification Values ({template.classification_values.length})
        </label>
        <div className="flex flex-wrap gap-2">
          {template.classification_values.map((value) => (
            <span
              key={value}
              className="px-2 py-1 bg-purple-100 text-purple-700 dark:bg-purple-900 dark:text-purple-300 rounded-md text-sm"
            >
              {value}
            </span>
          ))}
        </div>
      </div>

      {/* Detection Rules */}
      {template.detection_rules && template.detection_rules.length > 0 && (
        <div>
          <label className="block text-sm font-medium text-gray-500 dark:text-gray-400 mb-2">
            Detection Rules ({template.detection_rules.length})
          </label>
          <div className="space-y-2">
            {template.detection_rules.map((rule, index) => (
              <div
                key={index}
                className="p-3 bg-gray-50 dark:bg-gray-900 border border-gray-200 dark:border-gray-700 rounded-md"
              >
                <div className="flex items-center justify-between mb-2">
                  <span className="font-medium text-gray-900 dark:text-gray-100">
                    {rule.classification}
                  </span>
                  <span className={`px-2 py-0.5 text-xs rounded ${getConfidenceColor(rule.confidence)}`}>
                    {formatConfidence(rule.confidence)} confidence
                  </span>
                </div>
                <div className="text-xs text-gray-500 space-y-1">
                  {rule.conditions.markers && rule.conditions.markers.length > 0 && (
                    <p>Markers: {rule.conditions.markers.join(', ')}</p>
                  )}
                  {rule.conditions.name_patterns && rule.conditions.name_patterns.length > 0 && (
                    <p>Name patterns: {rule.conditions.name_patterns.join(', ')}</p>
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
        <label className="block text-sm font-medium text-gray-500 dark:text-gray-400 mb-1">
          Prompt Template
        </label>
        <pre className="p-3 bg-gray-50 dark:bg-gray-900 border border-gray-200 dark:border-gray-700 rounded-md overflow-x-auto text-xs text-gray-700 dark:text-gray-300 whitespace-pre-wrap">
          {template.prompt_template}
        </pre>
      </div>

      {/* Timestamps */}
      <div className="grid grid-cols-2 gap-4 text-sm">
        <div>
          <label className="block text-sm font-medium text-gray-500 dark:text-gray-400">
            Created
          </label>
          <p className="text-gray-600 dark:text-gray-400">
            {new Date(template.created_at).toLocaleString()}
          </p>
        </div>
        <div>
          <label className="block text-sm font-medium text-gray-500 dark:text-gray-400">
            Updated
          </label>
          <p className="text-gray-600 dark:text-gray-400">
            {new Date(template.updated_at).toLocaleString()}
          </p>
        </div>
      </div>

      {/* Close Button */}
      <div className="flex justify-end pt-4 border-t border-gray-200 dark:border-gray-700">
        <Button onClick={onClose}>Close</Button>
      </div>
    </div>
  )
}

// Helper: Default prompt template (matches backend DEFAULT_CLASS_CLASSIFICATION_PROMPT)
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

A method may belong to multiple categories. For example:
- A REST endpoint that validates input -> ["APIEndpoint", "Validator"]
- A getter method -> ["Accessor"]
- A business logic method -> ["BusinessLogic"]

Consider:
1. HTTP method annotations (@GetMapping, @PostMapping, @app.route)
2. Method naming patterns (get*, set*, find*, create*, update*, delete*, handle*, on*)
3. Return type and parameters
4. Business logic vs utility operations
5. Event handlers and callbacks

Respond with JSON: {"classifications": ["<value1>", "<value2>", ...], "confidence": <0.0-1.0>, "reason": "<explanation>"}`
  }

  // Default for Class, Module, Interface, Enum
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

A class may belong to multiple categories. For example:
- A JPA entity that implements Auditable -> ["Entity", "Auditable"]
- A controller that handles exceptions -> ["Controller", "ExceptionHandler"]
- A simple service -> ["Service"]

Consider:
1. Framework-specific patterns (Spring Boot: @Entity, @Service, @Controller; Django: models.Model; Rails: ActiveRecord::Base)
2. Naming conventions (UserService, OrderRepository, PaymentController)
3. Inheritance and interfaces (Exception, Repository, EventListener)
4. Package/module location (controller/, service/, model/, entity/)
5. Annotations and decorators
6. The project's business domain context

Respond with JSON: {"classifications": ["<value1>", "<value2>", ...], "confidence": <0.0-1.0>, "reason": "<explanation>"}`
}

export default ClassificationTemplatesPage
