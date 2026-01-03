// P7-035: EnrichmentTemplateListPage - List templates per entity type
// P9-040: Dynamic classification values from project configuration
// P-FILTER: Template filtering functionality
import { useState, useEffect, useMemo, useRef } from 'react'
import { useParams, Link } from 'react-router-dom'
import { Layout } from '@/components/layout'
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
import { enrichmentTemplatesApi } from '@/services/api/enrichment-templates'
import { classificationTemplatesApi } from '@/services/api/classification-templates'
import { dynamicNodeTypesApi } from '@/services/api/dynamic-node-types'
import { graphApi } from '@/services/api/graph'
import type {
  EnrichmentTemplate,
  DefaultEnrichmentTemplate,
  EnrichmentEntityType,
} from '@/types/enrichment-template'
import { getEntityTypeDisplayName } from '@/types/enrichment-template'
import { ArrowLeft, Search, X, ChevronDown } from 'lucide-react'

type TabType = 'all' | 'Class' | 'Method' | 'Module' | 'File'

export function EnrichmentTemplatesPage() {
  const { id: projectId } = useParams<{ id: string }>()

  const [templates, setTemplates] = useState<EnrichmentTemplate[]>([])
  const [defaultTemplates, setDefaultTemplates] = useState<DefaultEnrichmentTemplate[]>([])
  const [loading, setLoading] = useState(true)
  const [error, setError] = useState<string | null>(null)
  const [activeTab, setActiveTab] = useState<TabType>('all')

  // P-FILTER: Template filters state
  const [filters, setFilters] = useState<TemplateFilters>(defaultFilters)

  // P9-040: Dynamic classification values from project classification templates
  const [availableClassifications, setAvailableClassifications] = useState<Record<string, string[]>>({})

  // Dynamic node types for edge rule builder
  const [dynamicNodeTypes, setDynamicNodeTypes] = useState<string[]>([])

  // P9-041: Graph-based data (actual values from graph)
  const [graphDefinitionTypes, setGraphDefinitionTypes] = useState<string[]>([])
  const [graphClassifications, setGraphClassifications] = useState<string[]>([])

  // Modal states
  const [showCreateModal, setShowCreateModal] = useState(false)
  const [showEditModal, setShowEditModal] = useState(false)
  const [showDefaultsModal, setShowDefaultsModal] = useState(false)
  const [editingTemplate, setEditingTemplate] = useState<EnrichmentTemplate | null>(null)
  const [selectedEntityType, setSelectedEntityType] = useState<EnrichmentEntityType>('Class')
  const [saving, setSaving] = useState(false)

  // Import modal filter state
  const [importSearch, setImportSearch] = useState('')
  const [importEntityType, setImportEntityType] = useState<'all' | EnrichmentEntityType>('all')
  const [importClassifications, setImportClassifications] = useState<string[]>([])
  const [importIpaOnly, setImportIpaOnly] = useState(false)

  // Load templates, classifications, dynamic node types, and graph data
  useEffect(() => {
    loadTemplates()
    loadDefaultTemplates()
    loadAvailableClassifications()
    loadDynamicNodeTypes()
    loadGraphData()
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

  // Load dynamic node types for edge rule builder
  const loadDynamicNodeTypes = async () => {
    if (!projectId) return
    try {
      const types = await dynamicNodeTypesApi.list(projectId, { is_active: true })
      const nodeTypeNames = types.map(t => t.target_node_type).filter(Boolean)
      setDynamicNodeTypes([...new Set(nodeTypeNames)])
    } catch (e) {
      console.error('Failed to load dynamic node types:', e)
      // Not critical - edge builder will still work
    }
  }

  // P9-041: Load graph-based data (actual values from graph)
  const loadGraphData = async () => {
    if (!projectId) return
    try {
      // Load definition types from graph stats
      const stats = await graphApi.getStats(projectId)
      const defTypes = stats.nodes_by_type
        .map(n => n.definition_type ?? n.node_type)
        .filter((t): t is string => Boolean(t))
      setGraphDefinitionTypes([...new Set(defTypes)].sort())

      // Load classifications from graph
      const classData = await graphApi.getGraphClassifications(projectId)
      setGraphClassifications(classData.classifications)
    } catch (e) {
      console.error('Failed to load graph data:', e)
      // Not critical - will use template-based data
    }
  }

  // P-FILTER/P9-041: Compute all unique classifications (templates + graph)
  const allClassifications = useMemo(() => {
    const combined = new Set<string>()
    // Add template-based classifications
    if (availableClassifications) {
      Object.values(availableClassifications).flat().forEach(c => combined.add(c))
    }
    // Add graph-based classifications
    graphClassifications.forEach(c => combined.add(c))
    return [...combined].sort()
  }, [availableClassifications, graphClassifications])

  // P9-041: Compute all unique node types (dynamic + graph-based)
  const allDynamicNodeTypes = useMemo(() => {
    const combined = new Set<string>()
    // Add dynamic node types from dynamic_node_types table
    dynamicNodeTypes.forEach(t => combined.add(t))
    // Add actual definition_types from graph stats
    graphDefinitionTypes.forEach(t => combined.add(t))
    return [...combined].sort()
  }, [dynamicNodeTypes, graphDefinitionTypes])

  // Import modal: Compute unique classifications from default templates
  const defaultTemplateClassifications = useMemo(() => {
    const all = defaultTemplates.flatMap(t => t.node_classifications || [])
    return [...new Set(all)].sort()
  }, [defaultTemplates])

  // Import modal: Filter default templates
  const filteredDefaultTemplates = useMemo(() => {
    return defaultTemplates.filter(template => {
      // IPA only filter - check if template id or name contains "ipa"
      if (importIpaOnly) {
        const isIpa = template.id.toLowerCase().includes('ipa') ||
                      template.template_name.toLowerCase().includes('ipa')
        if (!isIpa) return false
      }

      // Search by name
      if (importSearch) {
        const searchLower = importSearch.toLowerCase()
        const nameMatch = template.template_name.toLowerCase().includes(searchLower)
        const descMatch = template.description?.toLowerCase().includes(searchLower)
        if (!nameMatch && !descMatch) return false
      }

      // Entity type filter
      if (importEntityType !== 'all' && template.entity_type !== importEntityType) {
        return false
      }

      // Classifications filter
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

  // P-FILTER: Apply tab and filter logic
  const filteredByTab = activeTab === 'all'
    ? templates
    : templates.filter(t => t.entity_type === activeTab)

  const filteredTemplates = useMemo(() => {
    return filteredByTab.filter(template => {
      // Search by name (case-insensitive)
      if (filters.search) {
        const searchLower = filters.search.toLowerCase()
        if (!template.template_name.toLowerCase().includes(searchLower)) {
          return false
        }
      }

      // Classifications filter (template must have at least one of the selected)
      if (filters.classifications.length > 0) {
        const templateClassifications = template.node_classifications || []
        const hasMatch = filters.classifications.some(c =>
          templateClassifications.includes(c)
        )
        if (!hasMatch) return false
      }

      // Template type filter
      if (filters.templateType === 'system' && !template.is_system) return false
      if (filters.templateType === 'custom' && template.is_system) return false

      // Status filter
      if (filters.status === 'active' && !template.is_active) return false
      if (filters.status === 'inactive' && template.is_active) return false

      return true
    })
  }, [filteredByTab, filters])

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
          {(['all', 'Class', 'Method', 'Module', 'File'] as TabType[]).map((tab) => (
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

      {/* P-FILTER: Filter Bar */}
      <TemplateFilterBar
        filters={filters}
        onChange={setFilters}
        onClear={() => setFilters(defaultFilters)}
        availableClassifications={allClassifications}
        resultCount={filteredTemplates.length}
        totalCount={filteredByTab.length}
      />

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
            // Reset filters when modal closes
            setImportSearch('')
            setImportEntityType('all')
            setImportClassifications([])
            setImportIpaOnly(false)
          }
        }}
        title="Import Default Template"
        className="max-w-4xl w-[90vw]"
      >
        <div className="space-y-4">
          <p className="text-gray-600 dark:text-gray-400">
            Choose a default template to import. You can customize it after importing.
          </p>

          {/* Filter Bar */}
          <div className="bg-gray-50 dark:bg-gray-900 border border-gray-200 dark:border-gray-700 rounded-lg p-4">
            <div className="flex flex-wrap items-center gap-3">
              {/* IPA Quick Filter Toggle */}
              <button
                type="button"
                onClick={() => setImportIpaOnly(!importIpaOnly)}
                className={`inline-flex items-center gap-2 px-3 py-2 text-sm font-medium rounded-md border transition-colors ${
                  importIpaOnly
                    ? 'bg-purple-100 dark:bg-purple-900 text-purple-700 dark:text-purple-300 border-purple-300 dark:border-purple-700'
                    : 'bg-white dark:bg-gray-800 text-gray-700 dark:text-gray-300 border-gray-300 dark:border-gray-600 hover:bg-gray-50 dark:hover:bg-gray-700'
                }`}
              >
                <span className="font-bold">IPA</span>
                <span className="px-1.5 py-0.5 text-xs bg-purple-200 dark:bg-purple-800 text-purple-800 dark:text-purple-200 rounded-full">
                  {ipaTemplateCount}
                </span>
              </button>

              {/* Search Input */}
              <div className="relative flex-1 min-w-[200px] max-w-md">
                <Search className="absolute left-3 top-1/2 -translate-y-1/2 h-4 w-4 text-gray-400" />
                <input
                  type="text"
                  placeholder="Search templates..."
                  value={importSearch}
                  onChange={(e) => setImportSearch(e.target.value)}
                  className="w-full pl-9 pr-3 py-2 border border-gray-300 dark:border-gray-600 rounded-md bg-white dark:bg-gray-800 text-sm text-gray-900 dark:text-gray-100 placeholder-gray-400 focus:outline-none focus:ring-2 focus:ring-blue-500 focus:border-transparent"
                />
              </div>

              {/* Entity Type Select */}
              <select
                value={importEntityType}
                onChange={(e) => setImportEntityType(e.target.value as 'all' | EnrichmentEntityType)}
                className="px-3 py-2 border border-gray-300 dark:border-gray-600 rounded-md bg-white dark:bg-gray-800 text-sm text-gray-900 dark:text-gray-100 focus:outline-none focus:ring-2 focus:ring-blue-500"
              >
                <option value="all">All Entity Types</option>
                <option value="Class">Class</option>
                <option value="Method">Method</option>
                <option value="Module">Module</option>
                <option value="File">File</option>
                <option value="Function">Function</option>
              </select>

              {/* Classifications Multi-Select Dropdown */}
              <ImportClassificationsDropdown
                selected={importClassifications}
                options={defaultTemplateClassifications}
                onToggle={(classification) => {
                  setImportClassifications(prev =>
                    prev.includes(classification)
                      ? prev.filter(c => c !== classification)
                      : [...prev, classification]
                  )
                }}
                onClear={() => setImportClassifications([])}
              />

              {/* Clear Filters */}
              {(importSearch || importEntityType !== 'all' || importClassifications.length > 0 || importIpaOnly) && (
                <button
                  type="button"
                  onClick={() => {
                    setImportSearch('')
                    setImportEntityType('all')
                    setImportClassifications([])
                    setImportIpaOnly(false)
                  }}
                  className="inline-flex items-center px-3 py-2 text-sm text-gray-600 dark:text-gray-400 hover:text-gray-900 dark:hover:text-gray-100 hover:bg-gray-100 dark:hover:bg-gray-700 rounded-md transition-colors"
                >
                  <X className="h-4 w-4 mr-1" />
                  Clear
                </button>
              )}
            </div>

            {/* Results Count */}
            {(importSearch || importEntityType !== 'all' || importClassifications.length > 0 || importIpaOnly) && (
              <p className="mt-3 text-sm text-gray-500 dark:text-gray-400">
                Showing {filteredDefaultTemplates.length} of {defaultTemplates.length} templates
              </p>
            )}
          </div>

          {/* Template List */}
          <div className="max-h-[50vh] overflow-y-auto space-y-3">
            {filteredDefaultTemplates.map((dt) => (
              <div
                key={dt.id}
                className="p-4 border border-gray-200 dark:border-gray-700 rounded-lg hover:border-blue-500 cursor-pointer transition-colors"
                onClick={() => handleCreateFromDefault(dt)}
              >
                <div className="flex items-center justify-between">
                  <div className="flex-1 min-w-0">
                    <h4 className="font-medium text-gray-900 dark:text-gray-100 truncate">
                      {dt.template_name}
                    </h4>
                    <p className="text-sm text-gray-500 line-clamp-2">{dt.description}</p>
                  </div>
                  <div className="flex items-center gap-2 ml-4 flex-shrink-0">
                    <span className="px-2 py-1 text-xs bg-blue-100 text-blue-700 dark:bg-blue-900 dark:text-blue-300 rounded">
                      {getEntityTypeDisplayName(dt.entity_type)}
                    </span>
                  </div>
                </div>
                <div className="mt-2 flex items-center gap-3 text-xs text-gray-400">
                  <span>{dt.required_fields.length} fields</span>
                  {dt.node_classifications && dt.node_classifications.length > 0 && (
                    <span className="flex items-center gap-1">
                      <span>Classifications:</span>
                      {dt.node_classifications.slice(0, 3).map(c => (
                        <span key={c} className="px-1.5 py-0.5 bg-gray-100 dark:bg-gray-700 rounded">
                          {c}
                        </span>
                      ))}
                      {dt.node_classifications.length > 3 && (
                        <span>+{dt.node_classifications.length - 3} more</span>
                      )}
                    </span>
                  )}
                </div>
              </div>
            ))}
            {filteredDefaultTemplates.length === 0 && defaultTemplates.length > 0 && (
              <p className="text-center text-gray-500 py-8">No templates match your filters</p>
            )}
            {defaultTemplates.length === 0 && (
              <p className="text-center text-gray-500 py-8">No default templates available</p>
            )}
          </div>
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

// Import Modal Classifications Dropdown Component
interface ImportClassificationsDropdownProps {
  selected: string[]
  options: string[]
  onToggle: (classification: string) => void
  onClear: () => void
}

function ImportClassificationsDropdown({
  selected,
  options,
  onToggle,
  onClear
}: ImportClassificationsDropdownProps) {
  const [isOpen, setIsOpen] = useState(false)
  const dropdownRef = useRef<HTMLDivElement>(null)

  // Close dropdown when clicking outside
  useEffect(() => {
    function handleClickOutside(event: MouseEvent) {
      if (dropdownRef.current && !dropdownRef.current.contains(event.target as Node)) {
        setIsOpen(false)
      }
    }
    document.addEventListener('mousedown', handleClickOutside)
    return () => document.removeEventListener('mousedown', handleClickOutside)
  }, [])

  return (
    <div className="relative" ref={dropdownRef}>
      <button
        type="button"
        onClick={() => setIsOpen(!isOpen)}
        className="flex items-center gap-2 px-3 py-2 border border-gray-300 dark:border-gray-600 rounded-md bg-white dark:bg-gray-800 text-sm text-gray-900 dark:text-gray-100 min-w-[150px] focus:outline-none focus:ring-2 focus:ring-blue-500"
      >
        <span className="flex-1 text-left">
          {selected.length === 0
            ? 'Classifications'
            : `${selected.length} selected`}
        </span>
        <ChevronDown className={`h-4 w-4 transition-transform ${isOpen ? 'rotate-180' : ''}`} />
      </button>

      {isOpen && (
        <div className="absolute z-50 mt-1 w-64 bg-white dark:bg-gray-800 border border-gray-200 dark:border-gray-700 rounded-lg shadow-lg">
          <div className="p-2 border-b border-gray-200 dark:border-gray-700 flex justify-between items-center">
            <span className="text-xs text-gray-500 dark:text-gray-400">Select classifications</span>
            {selected.length > 0 && (
              <button
                type="button"
                onClick={(e) => {
                  e.stopPropagation()
                  onClear()
                }}
                className="text-xs text-blue-600 dark:text-blue-400 hover:underline"
              >
                Clear all
              </button>
            )}
          </div>
          <div className="max-h-48 overflow-y-auto p-2">
            {options.length === 0 ? (
              <p className="text-sm text-gray-500 dark:text-gray-400 p-2 text-center">
                No classifications available
              </p>
            ) : (
              options.map(option => (
                <label
                  key={option}
                  className="flex items-center gap-2 p-2 hover:bg-gray-100 dark:hover:bg-gray-700 rounded cursor-pointer"
                >
                  <input
                    type="checkbox"
                    checked={selected.includes(option)}
                    onChange={() => onToggle(option)}
                    className="h-4 w-4 text-blue-600 border-gray-300 dark:border-gray-600 rounded focus:ring-blue-500"
                  />
                  <span className="text-sm text-gray-900 dark:text-gray-100">{option}</span>
                </label>
              ))
            )}
          </div>
        </div>
      )}
    </div>
  )
}

export default EnrichmentTemplatesPage
