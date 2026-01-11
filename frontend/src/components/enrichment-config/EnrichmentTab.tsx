// P9-040: EnrichmentTab - Enrichment templates and rules panel for Step 2 of Two-Step Enrichment
// Combines Templates section (from EnrichmentTemplatesPage) + Rules section (EnrichmentRuleEditor)

import { useState, useEffect, useMemo } from 'react'
import { Button } from '@/components/ui/Button'
import { Modal } from '@/components/ui/Modal'
import { Skeleton } from '@/components/ui/Skeleton'
import {
  TemplateEditor,
  TemplateFormData,
  TemplateFilterBar,
  defaultFilters,
  TemplateFilters
} from '@/components/enrichment-templates'
import { EnrichmentRuleEditor } from '@/components/enrichment-rules'
import { enrichmentTemplatesApi } from '@/services/api/enrichment-templates'
import { classificationTemplatesApi } from '@/services/api/classification-templates'
import { dynamicNodeTypesApi } from '@/services/api/dynamic-node-types'
import { graphApi } from '@/services/api/graph'
import { useProject } from '@/hooks/useProjects'
import type {
  EnrichmentTemplate,
  DefaultEnrichmentTemplate,
  EnrichmentEntityType,
} from '@/types/enrichment-template'
import { getEntityTypeDisplayName } from '@/types/enrichment-template'
import { Plus, FileEdit, ToggleRight, Search } from 'lucide-react'
import type { HighlightState } from './index'

type TabType = 'all' | 'Class' | 'Method' | 'Module' | 'File'

interface EnrichmentTabProps {
  projectId: string
  onHover: (state: Partial<HighlightState>) => void
  onDataChange: () => void
}

export function EnrichmentTab({ projectId, onHover, onDataChange }: EnrichmentTabProps) {
  const [templates, setTemplates] = useState<EnrichmentTemplate[]>([])
  const [defaultTemplates, setDefaultTemplates] = useState<DefaultEnrichmentTemplate[]>([])
  const [loading, setLoading] = useState(true)
  const [error, setError] = useState<string | null>(null)
  const [activeTab, setActiveTab] = useState<TabType>('all')

  // Template filters
  const [filters, setFilters] = useState<TemplateFilters>(defaultFilters)

  // Dynamic classification values from project classification templates
  const [availableClassifications, setAvailableClassifications] = useState<Record<string, string[]>>({})

  // Dynamic node types
  const [dynamicNodeTypes, setDynamicNodeTypes] = useState<string[]>([])

  // Graph-based data
  const [graphDefinitionTypes, setGraphDefinitionTypes] = useState<string[]>([])
  const [graphClassifications, setGraphClassifications] = useState<string[]>([])

  // Modal states
  const [showCreateModal, setShowCreateModal] = useState(false)
  const [showEditModal, setShowEditModal] = useState(false)
  const [showDefaultsModal, setShowDefaultsModal] = useState(false)
  const [editingTemplate, setEditingTemplate] = useState<EnrichmentTemplate | null>(null)
  const [selectedEntityType, setSelectedEntityType] = useState<EnrichmentEntityType>('Class')
  const [saving, setSaving] = useState(false)

  // Import modal filters
  const [importSearch, setImportSearch] = useState('')
  const [importEntityType, setImportEntityType] = useState<'all' | EnrichmentEntityType>('all')
  const [importClassifications, setImportClassifications] = useState<string[]>([])
  const [importIpaOnly, setImportIpaOnly] = useState(false)

  // Fetch project to check status
  const { data: projectData } = useProject(projectId)
  const isEnriched = projectData?.project?.status === 'enriched'

  // Load templates, classifications, dynamic node types, and graph data
  useEffect(() => {
    loadTemplates()
    loadDefaultTemplates()
    loadAvailableClassifications()
    loadDynamicNodeTypes()
    loadGraphData()
  }, [projectId])

  const loadTemplates = async () => {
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

  const loadAvailableClassifications = async () => {
    try {
      const classifications = await classificationTemplatesApi.getAvailableClassifications(projectId)
      setAvailableClassifications(classifications)
    } catch (e) {
      console.error('Failed to load classifications:', e)
    }
  }

  const loadDynamicNodeTypes = async () => {
    try {
      const types = await dynamicNodeTypesApi.list(projectId, { is_active: true })
      const nodeTypeNames = types.map(t => t.target_node_type).filter(Boolean)
      setDynamicNodeTypes([...new Set(nodeTypeNames)])
    } catch (e) {
      console.error('Failed to load dynamic node types:', e)
    }
  }

  const loadGraphData = async () => {
    try {
      const stats = await graphApi.getStats(projectId)
      const defTypes = stats.nodes_by_type
        .map(n => n.definition_type ?? n.node_type)
        .filter((t): t is string => Boolean(t))
      setGraphDefinitionTypes([...new Set(defTypes)].sort())

      const classData = await graphApi.getGraphClassifications(projectId)
      setGraphClassifications(classData.classifications)
    } catch (e) {
      console.error('Failed to load graph data:', e)
    }
  }

  // Compute all unique classifications (templates + graph)
  const allClassifications = useMemo(() => {
    const combined = new Set<string>()
    if (availableClassifications) {
      Object.values(availableClassifications).flat().forEach(c => combined.add(c))
    }
    graphClassifications.forEach(c => combined.add(c))
    return [...combined].sort()
  }, [availableClassifications, graphClassifications])

  // Compute all unique node types (dynamic + graph-based)
  const allDynamicNodeTypes = useMemo(() => {
    const combined = new Set<string>()
    dynamicNodeTypes.forEach(t => combined.add(t))
    graphDefinitionTypes.forEach(t => combined.add(t))
    return [...combined].sort()
  }, [dynamicNodeTypes, graphDefinitionTypes])

  // Import modal: Filter default templates
  const filteredDefaultTemplates = useMemo(() => {
    return defaultTemplates.filter(template => {
      if (importIpaOnly) {
        const isIpa = template.id.toLowerCase().includes('ipa') ||
                      template.template_name.toLowerCase().includes('ipa')
        if (!isIpa) return false
      }

      if (importSearch) {
        const searchLower = importSearch.toLowerCase()
        const nameMatch = template.template_name.toLowerCase().includes(searchLower)
        const descMatch = template.description?.toLowerCase().includes(searchLower)
        if (!nameMatch && !descMatch) return false
      }

      if (importEntityType !== 'all' && template.entity_type !== importEntityType) {
        return false
      }

      if (importClassifications.length > 0) {
        const templateClassifications = template.node_classifications || []
        const hasMatch = importClassifications.some(c => templateClassifications.includes(c))
        if (!hasMatch) return false
      }

      return true
    })
  }, [defaultTemplates, importSearch, importEntityType, importClassifications, importIpaOnly])

  // Count IPA templates for badge
  const ipaTemplateCount = useMemo(() => {
    return defaultTemplates.filter(t =>
      t.id.toLowerCase().includes('ipa') ||
      t.template_name.toLowerCase().includes('ipa')
    ).length
  }, [defaultTemplates])

  // Apply tab and filter logic
  const filteredByTab = activeTab === 'all'
    ? templates
    : templates.filter(t => t.entity_type === activeTab)

  const filteredTemplates = useMemo(() => {
    return filteredByTab.filter(template => {
      if (filters.search) {
        const searchLower = filters.search.toLowerCase()
        if (!template.template_name.toLowerCase().includes(searchLower)) {
          return false
        }
      }

      if (filters.classifications.length > 0) {
        const templateClassifications = template.node_classifications || []
        const hasMatch = filters.classifications.some(c =>
          templateClassifications.includes(c)
        )
        if (!hasMatch) return false
      }

      if (filters.templateType === 'system' && !template.is_system) return false
      if (filters.templateType === 'custom' && template.is_system) return false

      if (filters.status === 'active' && !template.is_active) return false
      if (filters.status === 'inactive' && template.is_active) return false

      return true
    })
  }, [filteredByTab, filters])

  const handleCreateFromDefault = async (defaultTemplate: DefaultEnrichmentTemplate) => {
    setSaving(true)
    try {
      await enrichmentTemplatesApi.createFromDefault(projectId, {
        default_template_id: defaultTemplate.id,
      })
      setShowDefaultsModal(false)
      await loadTemplates()
      onDataChange()
    } catch (e) {
      console.error('Failed to create from default:', e)
    } finally {
      setSaving(false)
    }
  }

  const handleSaveTemplate = async (data: TemplateFormData) => {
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
          output_fields: data.output_fields,
          edge_rules: data.edge_rules,
          priority: data.priority,
          override_existing: data.override_existing,
        })
        setShowEditModal(false)
      } else {
        await enrichmentTemplatesApi.create(projectId, data)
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

  const handleActivate = async (template: EnrichmentTemplate) => {
    try {
      await enrichmentTemplatesApi.activate(projectId, template.id)
      await loadTemplates()
      onDataChange()
    } catch (e) {
      console.error('Failed to activate template:', e)
    }
  }

  const handleDelete = async (template: EnrichmentTemplate) => {
    if (template.is_system) return
    if (!confirm(`Delete template "${template.template_name}"?`)) return
    try {
      await enrichmentTemplatesApi.delete(projectId, template.id)
      await loadTemplates()
      onDataChange()
    } catch (e) {
      console.error('Failed to delete template:', e)
    }
  }

  const openEditModal = async (template: EnrichmentTemplate) => {
    try {
      const fullTemplate = await enrichmentTemplatesApi.getById(projectId, template.id)
      setEditingTemplate(fullTemplate)
      setShowEditModal(true)
    } catch (e) {
      console.error('Failed to load template details:', e)
      setEditingTemplate(template)
      setShowEditModal(true)
    }
  }

  const openCreateModal = (entityType: EnrichmentEntityType) => {
    setSelectedEntityType(entityType)
    setShowCreateModal(true)
  }

  return (
    <div className="space-y-6">
      {/* Info Card */}
      <div className="p-3 bg-blue-50 dark:bg-blue-900/20 border border-blue-200 dark:border-blue-800 rounded-lg">
        <div className="flex items-start gap-2">
          <FileEdit className="h-4 w-4 text-blue-600 dark:text-blue-400 mt-0.5 flex-shrink-0" />
          <div>
            <h4 className="text-sm font-medium text-blue-900 dark:text-blue-100">Step 2: Deep Enrichment</h4>
            <p className="text-xs text-blue-700 dark:text-blue-300 mt-1">
              Templates define what information to extract. Rules control which template to use based on classification.
            </p>
          </div>
        </div>
      </div>

      {/* TEMPLATES SECTION */}
      <div className="border border-gray-200 dark:border-gray-700 rounded-lg">
        <div className="p-3 border-b border-gray-200 dark:border-gray-700 bg-gray-50 dark:bg-gray-900">
          <div className="flex items-center justify-between">
            <h3 className="text-sm font-semibold text-gray-900 dark:text-gray-100">Templates</h3>
            <div className="flex gap-2">
              <Button variant="outline" size="sm" onClick={() => setShowDefaultsModal(true)}>
                Import
              </Button>
              <Button size="sm" onClick={() => openCreateModal('Class')}>
                <Plus className="h-3.5 w-3.5 mr-1" />
                Create
              </Button>
            </div>
          </div>
        </div>

        <div className="p-3 space-y-3">
          {/* Tabs */}
          <div className="border-b border-gray-200 dark:border-gray-700 -mx-3 px-3">
            <nav className="flex gap-3 overflow-x-auto -mb-px">
              {(['all', 'Class', 'Method', 'Module', 'File'] as TabType[]).map((tab) => (
                <button
                  key={tab}
                  onClick={() => setActiveTab(tab)}
                  className={`pb-2 px-1 text-xs font-medium border-b-2 transition-colors whitespace-nowrap ${
                    activeTab === tab
                      ? 'border-blue-500 text-blue-600 dark:text-blue-400'
                      : 'border-transparent text-gray-500 hover:text-gray-700 dark:text-gray-400'
                  }`}
                >
                  {tab === 'all' ? 'All' : getEntityTypeDisplayName(tab)}
                  {tab !== 'all' && (
                    <span className="ml-1 px-1.5 py-0.5 text-xs bg-gray-100 dark:bg-gray-800 rounded-full">
                      {templates.filter(t => t.entity_type === tab).length}
                    </span>
                  )}
                </button>
              ))}
            </nav>
          </div>

          {/* Filter Bar */}
          <TemplateFilterBar
            filters={filters}
            onChange={setFilters}
            onClear={() => setFilters(defaultFilters)}
            availableClassifications={allClassifications}
            resultCount={filteredTemplates.length}
            totalCount={filteredByTab.length}
          />

          {/* Templates List */}
          {loading ? (
            <div className="space-y-2">
              {[1, 2].map((i) => (
                <Skeleton key={i} className="h-16" />
              ))}
            </div>
          ) : error ? (
            <div className="text-center py-6 text-red-500 text-sm">{error}</div>
          ) : filteredTemplates.length === 0 ? (
            <div className="text-center py-6">
              <p className="text-sm text-gray-500 dark:text-gray-400 mb-2">
                No templates found. Create one or import from defaults.
              </p>
              <Button variant="outline" size="sm" onClick={() => setShowDefaultsModal(true)}>
                Import Default
              </Button>
            </div>
          ) : (
            <div className="space-y-2">
              {filteredTemplates.map((template) => (
                <TemplateCard
                  key={template.id}
                  template={template}
                  onEdit={() => openEditModal(template)}
                  onActivate={() => handleActivate(template)}
                  onDelete={() => handleDelete(template)}
                  onHover={(templateId) => onHover({ templateId })}
                />
              ))}
            </div>
          )}
        </div>
      </div>

      {/* RULES SECTION */}
      <div className="border border-gray-200 dark:border-gray-700 rounded-lg">
        <div className="p-3 border-b border-gray-200 dark:border-gray-700 bg-gray-50 dark:bg-gray-900">
          <h3 className="text-sm font-semibold text-gray-900 dark:text-gray-100">Enrichment Rules</h3>
        </div>
        <div className="p-3">
          <EnrichmentRuleEditor
            projectId={projectId}
            templates={templates.map(t => ({
              id: t.id,
              template_name: t.template_name,
              entity_type: t.entity_type,
            }))}
            onRulesChange={onDataChange}
            availableClassifications={availableClassifications}
            canRunSelective={isEnriched}
          />
        </div>
      </div>

      {/* Create Modal */}
      <Modal
        open={showCreateModal}
        onOpenChange={setShowCreateModal}
        title="Create Enrichment Template"
        className="max-w-3xl w-[85vw]"
      >
        <TemplateEditor
          entityType={selectedEntityType}
          onSave={handleSaveTemplate}
          onCancel={() => setShowCreateModal(false)}
          isLoading={saving}
          availableClassifications={availableClassifications}
          dynamicNodeTypes={allDynamicNodeTypes}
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
        className="max-w-3xl w-[85vw]"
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
            dynamicNodeTypes={allDynamicNodeTypes}
          />
        )}
      </Modal>

      {/* Default Templates Modal */}
      <Modal
        open={showDefaultsModal}
        onOpenChange={(open) => {
          setShowDefaultsModal(open)
          if (!open) {
            setImportSearch('')
            setImportEntityType('all')
            setImportClassifications([])
            setImportIpaOnly(false)
          }
        }}
        title="Import Default Template"
        className="max-w-3xl w-[85vw]"
      >
        <div className="space-y-3">
          <p className="text-sm text-gray-600 dark:text-gray-400">
            Choose a default template to import. You can customize it after importing.
          </p>

          {/* Filter Bar */}
          <div className="bg-gray-50 dark:bg-gray-900 border border-gray-200 dark:border-gray-700 rounded-lg p-3">
            <div className="flex flex-wrap items-center gap-2">
              {/* IPA Quick Filter */}
              <button
                type="button"
                onClick={() => setImportIpaOnly(!importIpaOnly)}
                className={`inline-flex items-center gap-1.5 px-2.5 py-1.5 text-xs font-medium rounded-md border transition-colors ${
                  importIpaOnly
                    ? 'bg-purple-100 dark:bg-purple-900 text-purple-700 dark:text-purple-300 border-purple-300'
                    : 'bg-white dark:bg-gray-800 text-gray-700 dark:text-gray-300 border-gray-300 hover:bg-gray-50'
                }`}
              >
                <span className="font-bold">IPA</span>
                <span className="px-1.5 py-0.5 text-xs bg-purple-200 dark:bg-purple-800 rounded-full">
                  {ipaTemplateCount}
                </span>
              </button>

              {/* Search */}
              <div className="relative flex-1 min-w-[150px]">
                <Search className="absolute left-2 top-1/2 -translate-y-1/2 h-3.5 w-3.5 text-gray-400" />
                <input
                  type="text"
                  placeholder="Search..."
                  value={importSearch}
                  onChange={(e) => setImportSearch(e.target.value)}
                  className="w-full pl-7 pr-2 py-1.5 border border-gray-300 dark:border-gray-600 rounded-md bg-white dark:bg-gray-800 text-xs"
                />
              </div>

              {/* Entity Type */}
              <select
                value={importEntityType}
                onChange={(e) => setImportEntityType(e.target.value as 'all' | EnrichmentEntityType)}
                className="px-2 py-1.5 border border-gray-300 dark:border-gray-600 rounded-md bg-white dark:bg-gray-800 text-xs"
              >
                <option value="all">All Types</option>
                <option value="Class">Class</option>
                <option value="Method">Method</option>
                <option value="Module">Module</option>
                <option value="File">File</option>
              </select>
            </div>

            {/* Results count */}
            <div className="mt-2 text-xs text-gray-500">
              Showing {filteredDefaultTemplates.length} of {defaultTemplates.length} templates
            </div>
          </div>

          {/* Default Templates List */}
          <div className="max-h-[50vh] overflow-y-auto space-y-2">
            {filteredDefaultTemplates.map((template) => (
              <div
                key={template.id}
                className="p-3 bg-gray-50 dark:bg-gray-900 border border-gray-200 dark:border-gray-700 rounded-lg hover:border-blue-300 transition-colors"
              >
                <div className="flex items-start justify-between gap-2">
                  <div className="flex-1 min-w-0">
                    <div className="flex items-center gap-2 flex-wrap">
                      <h4 className="font-medium text-sm text-gray-900 dark:text-gray-100 truncate">
                        {template.template_name}
                      </h4>
                      <span className="px-1.5 py-0.5 text-xs bg-blue-100 text-blue-700 dark:bg-blue-900 dark:text-blue-300 rounded flex-shrink-0">
                        {getEntityTypeDisplayName(template.entity_type)}
                      </span>
                      {template.node_classifications && template.node_classifications.length > 0 && (
                        <div className="flex gap-1 flex-wrap">
                          {template.node_classifications.map((c) => (
                            <span
                              key={c}
                              className="px-1.5 py-0.5 text-xs bg-orange-100 text-orange-700 dark:bg-orange-900 dark:text-orange-300 rounded"
                            >
                              {c}
                            </span>
                          ))}
                        </div>
                      )}
                    </div>
                    {template.description && (
                      <p className="mt-1 text-xs text-gray-500 line-clamp-2">{template.description}</p>
                    )}
                  </div>
                  <Button
                    size="sm"
                    onClick={() => handleCreateFromDefault(template)}
                    disabled={saving}
                  >
                    Import
                  </Button>
                </div>
              </div>
            ))}
          </div>
        </div>
      </Modal>
    </div>
  )
}

// Template Card Component (compact design for sidebar)
interface TemplateCardProps {
  template: EnrichmentTemplate
  onEdit: () => void
  onActivate: () => void
  onDelete: () => void
  onHover: (templateId: string | null) => void
}

function TemplateCard({ template, onEdit, onActivate, onDelete, onHover }: TemplateCardProps) {
  return (
    <div
      className="p-2 bg-white dark:bg-gray-800 border border-gray-200 dark:border-gray-700 rounded-lg hover:border-blue-300 dark:hover:border-blue-700 transition-colors"
      onMouseEnter={() => onHover(template.id)}
      onMouseLeave={() => onHover(null)}
    >
      <div className="flex items-start justify-between gap-2">
        <div className="flex-1 min-w-0">
          <div className="flex items-center gap-1.5 flex-wrap">
            <h4 className="font-medium text-xs text-gray-900 dark:text-gray-100 truncate">
              {template.template_name}
            </h4>
            <span className="px-1.5 py-0.5 text-xs bg-blue-100 text-blue-700 dark:bg-blue-900 dark:text-blue-300 rounded flex-shrink-0">
              {getEntityTypeDisplayName(template.entity_type)}
            </span>
            {template.is_system && (
              <span className="px-1.5 py-0.5 text-xs bg-purple-100 text-purple-700 dark:bg-purple-900 dark:text-purple-300 rounded flex-shrink-0">
                System
              </span>
            )}
            {template.is_active && (
              <span className="px-1.5 py-0.5 text-xs bg-green-100 text-green-700 dark:bg-green-900 dark:text-green-300 rounded flex-shrink-0">
                Active
              </span>
            )}
          </div>
          {template.node_classifications && template.node_classifications.length > 0 && (
            <div className="mt-1 flex gap-1 flex-wrap">
              {template.node_classifications.slice(0, 3).map((c) => (
                <span
                  key={c}
                  className="px-1.5 py-0.5 text-xs bg-orange-100 text-orange-700 dark:bg-orange-900 dark:text-orange-300 rounded"
                >
                  {c}
                </span>
              ))}
              {template.node_classifications.length > 3 && (
                <span className="px-1.5 py-0.5 text-xs text-gray-500">
                  +{template.node_classifications.length - 3}
                </span>
              )}
            </div>
          )}
        </div>
        <div className="flex items-center gap-1 flex-shrink-0">
          <button onClick={onEdit} className="p-1 text-gray-500 hover:text-blue-600 text-xs" title="Edit">
            Edit
          </button>
          {!template.is_active && (
            <button onClick={onActivate} className="p-1 text-gray-500 hover:text-green-600 text-xs" title="Activate">
              <ToggleRight className="h-3.5 w-3.5" />
            </button>
          )}
          {!template.is_system && (
            <button onClick={onDelete} className="p-1 text-gray-500 hover:text-red-600 text-xs" title="Delete">
              Del
            </button>
          )}
        </div>
      </div>
    </div>
  )
}
