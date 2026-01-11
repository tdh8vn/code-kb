// DynamicNodeTypeModal - Full-featured modal for creating/editing dynamic node types
// Based on DynamicNodeTypeEditor functionality

import { useState, useCallback, useEffect } from 'react'
import {
  Plus,
  Save,
  X,
  ToggleLeft,
  ToggleRight,
  AlertCircle,
  Eye,
} from 'lucide-react'
import { Modal } from '@/components/ui/Modal'
import { Button } from '@/components/ui/Button'
import { dynamicNodeTypesApi } from '@/services/api/dynamic-node-types'
import type {
  DynamicNodeType,
  CreateDynamicNodeTypeRequest,
  OutputFieldDef,
  EdgeRule,
} from '@/types/dynamic-node-type'
import { OutputFieldsBuilder } from './OutputFieldsBuilder'
import { EdgeRuleBuilder } from './EdgeRuleBuilder'

interface EditingType {
  id?: string
  rule_name: string
  description: string
  file_patterns: string[]
  target_node_type: string
  extraction_prompt: string
  output_fields: OutputFieldDef[]
  edge_rules: EdgeRule[]
  priority: number
  is_active: boolean
}

const DEFAULT_TYPE: EditingType = {
  rule_name: '',
  description: '',
  file_patterns: [],
  target_node_type: '',
  extraction_prompt: '',
  output_fields: [],
  edge_rules: [],
  priority: 0,
  is_active: true,
}

// Common target node types for dynamic extraction
const TARGET_NODE_TYPES = [
  'View',
  'Template',
  'Page',
  'Component',
  'Config',
  'Schema',
  'Route',
  'Endpoint',
  'Resource',
]

interface DynamicNodeTypeModalProps {
  isOpen: boolean
  onClose: () => void
  projectId: string
  /** Type to edit, or undefined for new type */
  nodeType?: DynamicNodeType
  /** Initial file patterns for new type */
  initialPatterns?: string[]
  /** Existing dynamic node types for edge rule suggestions */
  existingTypes?: DynamicNodeType[]
  onTypeSaved: () => void
}

export function DynamicNodeTypeModal({
  isOpen,
  onClose,
  projectId,
  nodeType,
  initialPatterns,
  existingTypes = [],
  onTypeSaved,
}: DynamicNodeTypeModalProps) {
  // Editing state
  const [editingType, setEditingType] = useState<EditingType>(DEFAULT_TYPE)
  const [isSaving, setIsSaving] = useState(false)
  const [error, setError] = useState<string | null>(null)

  // File patterns input
  const [patternInput, setPatternInput] = useState('')

  // Preview state
  const [previewLoading, setPreviewLoading] = useState(false)
  const [previewResult, setPreviewResult] = useState<{
    total: number
    samples: string[]
  } | null>(null)

  // Active tab in editor
  const [activeTab, setActiveTab] = useState<'basic' | 'extraction' | 'edges'>('basic')

  // Initialize form when modal opens
  useEffect(() => {
    if (!isOpen) return

    if (nodeType) {
      // Editing existing type
      setEditingType({
        id: nodeType.id,
        rule_name: nodeType.rule_name,
        description: nodeType.description || '',
        file_patterns: nodeType.file_patterns,
        target_node_type: nodeType.target_node_type,
        extraction_prompt: nodeType.extraction_prompt,
        output_fields: nodeType.output_fields,
        edge_rules: nodeType.edge_rules,
        priority: nodeType.priority,
        is_active: nodeType.is_active,
      })
    } else {
      // Creating new type
      setEditingType({
        ...DEFAULT_TYPE,
        file_patterns: initialPatterns || [],
      })
    }

    setPatternInput('')
    setPreviewResult(null)
    setActiveTab('basic')
    setError(null)
  }, [isOpen, nodeType, initialPatterns])

  // Save type (create or update)
  const handleSave = useCallback(async () => {
    // Validate
    if (!editingType.rule_name.trim()) {
      setError('Rule name is required')
      return
    }
    if (editingType.file_patterns.length === 0) {
      setError('At least one file pattern is required')
      return
    }
    if (!editingType.target_node_type.trim()) {
      setError('Target node type is required')
      return
    }
    if (!editingType.extraction_prompt.trim()) {
      setError('Extraction prompt is required')
      return
    }
    if (editingType.output_fields.length === 0) {
      setError('At least one output field is required')
      return
    }

    setIsSaving(true)
    setError(null)

    try {
      const request: CreateDynamicNodeTypeRequest = {
        rule_name: editingType.rule_name,
        description: editingType.description || undefined,
        file_patterns: editingType.file_patterns,
        target_node_type: editingType.target_node_type,
        extraction_prompt: editingType.extraction_prompt,
        output_fields: editingType.output_fields,
        edge_rules: editingType.edge_rules,
        priority: editingType.priority,
        is_active: editingType.is_active,
      }

      if (editingType.id) {
        await dynamicNodeTypesApi.update(projectId, editingType.id, request)
      } else {
        await dynamicNodeTypesApi.create(projectId, request)
      }

      onTypeSaved()
      onClose()
    } catch (err: unknown) {
      setError(err instanceof Error ? err.message : 'Failed to save dynamic node type')
    } finally {
      setIsSaving(false)
    }
  }, [editingType, projectId, onTypeSaved, onClose])

  // Add file pattern
  const handleAddPattern = useCallback(() => {
    if (!patternInput.trim()) return
    if (editingType.file_patterns.includes(patternInput.trim())) {
      setError('Pattern already exists')
      return
    }
    setEditingType({
      ...editingType,
      file_patterns: [...editingType.file_patterns, patternInput.trim()],
    })
    setPatternInput('')
    setPreviewResult(null)
  }, [editingType, patternInput])

  // Remove file pattern
  const handleRemovePattern = useCallback((index: number) => {
    const newPatterns = editingType.file_patterns.filter((_, i) => i !== index)
    setEditingType({ ...editingType, file_patterns: newPatterns })
    setPreviewResult(null)
  }, [editingType])

  // Preview matching files
  const handlePreview = useCallback(async () => {
    if (editingType.file_patterns.length === 0) {
      setError('Add file patterns first')
      return
    }

    setPreviewLoading(true)
    setError(null)

    try {
      const result = await dynamicNodeTypesApi.previewMatches(projectId, {
        file_patterns: editingType.file_patterns,
        limit: 10,
      })
      setPreviewResult({
        total: result.total_matches,
        samples: result.sample_files,
      })
    } catch (err: unknown) {
      setError(err instanceof Error ? err.message : 'Failed to preview matches')
    } finally {
      setPreviewLoading(false)
    }
  }, [editingType.file_patterns, projectId])

  // Update output fields
  const handleOutputFieldsChange = useCallback((fields: OutputFieldDef[]) => {
    setEditingType(prev => ({ ...prev, output_fields: fields }))
  }, [])

  // Update edge rules
  const handleEdgeRulesChange = useCallback((rules: EdgeRule[]) => {
    setEditingType(prev => ({ ...prev, edge_rules: rules }))
  }, [])

  return (
    <Modal
      open={isOpen}
      onOpenChange={(open) => !open && onClose()}
      title={editingType.id ? 'Edit Dynamic Node Type' : 'New Dynamic Node Type'}
      description="Define rules to extract structured data from files using LLM"
      className="max-w-4xl max-h-[90vh] overflow-hidden flex flex-col"
    >
      <div className="flex-1 overflow-y-auto">
        <div className="space-y-4 mt-4">
          {/* Error message */}
          {error && (
            <div className="bg-red-50 border border-red-200 rounded-lg p-3 flex items-center gap-2 text-red-700">
              <AlertCircle className="h-4 w-4 flex-shrink-0" />
              <span className="text-sm">{error}</span>
              <button onClick={() => setError(null)} className="ml-auto">
                <X className="h-4 w-4" />
              </button>
            </div>
          )}

          {/* Tab navigation */}
          <div className="border-b border-gray-200">
            <nav className="flex">
              <button
                onClick={() => setActiveTab('basic')}
                className={`px-4 py-2 text-sm font-medium border-b-2 ${
                  activeTab === 'basic'
                    ? 'border-orange-600 text-orange-600'
                    : 'border-transparent text-gray-500 hover:text-gray-700'
                }`}
              >
                Basic Info
              </button>
              <button
                onClick={() => setActiveTab('extraction')}
                className={`px-4 py-2 text-sm font-medium border-b-2 ${
                  activeTab === 'extraction'
                    ? 'border-orange-600 text-orange-600'
                    : 'border-transparent text-gray-500 hover:text-gray-700'
                }`}
              >
                Extraction
              </button>
              <button
                onClick={() => setActiveTab('edges')}
                className={`px-4 py-2 text-sm font-medium border-b-2 ${
                  activeTab === 'edges'
                    ? 'border-orange-600 text-orange-600'
                    : 'border-transparent text-gray-500 hover:text-gray-700'
                }`}
              >
                Edge Rules
              </button>
            </nav>
          </div>

          {/* Tab content */}
          <div className="space-y-4">
            {activeTab === 'basic' && (
              <>
                <div className="grid grid-cols-2 gap-4">
                  {/* Rule name */}
                  <div>
                    <label className="block text-sm font-medium text-gray-700 mb-1">
                      Rule Name *
                    </label>
                    <input
                      type="text"
                      value={editingType.rule_name}
                      onChange={(e) => setEditingType({ ...editingType, rule_name: e.target.value })}
                      placeholder="e.g., JSP Views"
                      className="w-full border border-gray-300 rounded-md px-3 py-2 text-sm focus:ring-orange-500 focus:border-orange-500"
                    />
                  </div>

                  {/* Target node type */}
                  <div>
                    <label className="block text-sm font-medium text-gray-700 mb-1">
                      Target Node Type *
                    </label>
                    <input
                      type="text"
                      list="target-node-types"
                      value={editingType.target_node_type}
                      onChange={(e) => setEditingType({ ...editingType, target_node_type: e.target.value })}
                      placeholder="e.g., View, Template, Page"
                      className="w-full border border-gray-300 rounded-md px-3 py-2 text-sm focus:ring-orange-500 focus:border-orange-500"
                    />
                    <datalist id="target-node-types">
                      {TARGET_NODE_TYPES.map((t) => (
                        <option key={t} value={t} />
                      ))}
                    </datalist>
                  </div>
                </div>

                {/* Description */}
                <div>
                  <label className="block text-sm font-medium text-gray-700 mb-1">
                    Description
                  </label>
                  <input
                    type="text"
                    value={editingType.description}
                    onChange={(e) => setEditingType({ ...editingType, description: e.target.value })}
                    placeholder="Optional description of this rule"
                    className="w-full border border-gray-300 rounded-md px-3 py-2 text-sm focus:ring-orange-500 focus:border-orange-500"
                  />
                </div>

                {/* File patterns */}
                <div>
                  <label className="block text-sm font-medium text-gray-700 mb-1">
                    File Patterns *
                  </label>
                  <div className="flex gap-2 mb-2">
                    <input
                      type="text"
                      value={patternInput}
                      onChange={(e) => setPatternInput(e.target.value)}
                      onKeyDown={(e) => e.key === 'Enter' && handleAddPattern()}
                      placeholder="e.g., *.jsp, **/*.html"
                      className="flex-1 font-mono border border-gray-300 rounded-md px-3 py-2 text-sm focus:ring-orange-500 focus:border-orange-500"
                    />
                    <Button variant="outline" onClick={handleAddPattern}>
                      <Plus className="h-4 w-4" />
                    </Button>
                    <Button
                      variant="outline"
                      onClick={handlePreview}
                      loading={previewLoading}
                      disabled={editingType.file_patterns.length === 0}
                    >
                      <Eye className="h-4 w-4 mr-1" />
                      Preview
                    </Button>
                  </div>

                  {/* Pattern list */}
                  {editingType.file_patterns.length > 0 && (
                    <div className="flex flex-wrap gap-2 mb-2">
                      {editingType.file_patterns.map((pattern, index) => (
                        <span
                          key={index}
                          className="inline-flex items-center gap-1 px-2 py-1 bg-orange-100 text-orange-700 rounded text-sm font-mono"
                        >
                          {pattern}
                          <button
                            onClick={() => handleRemovePattern(index)}
                            className="text-orange-500 hover:text-orange-700"
                          >
                            <X className="h-3 w-3" />
                          </button>
                        </span>
                      ))}
                    </div>
                  )}

                  {/* Preview result */}
                  {previewResult && (
                    <div className="bg-white border border-gray-200 rounded-md p-3 mt-2">
                      <p className="text-sm font-medium text-gray-700 mb-2">
                        Found {previewResult.total} matching files
                      </p>
                      {previewResult.samples.length > 0 && (
                        <ul className="text-xs font-mono text-gray-600 space-y-1">
                          {previewResult.samples.map((file, i) => (
                            <li key={i} className="truncate">{file}</li>
                          ))}
                          {previewResult.total > previewResult.samples.length && (
                            <li className="text-gray-400">
                              ... and {previewResult.total - previewResult.samples.length} more
                            </li>
                          )}
                        </ul>
                      )}
                    </div>
                  )}
                </div>

                <div className="grid grid-cols-2 gap-4">
                  {/* Priority */}
                  <div>
                    <label className="block text-sm font-medium text-gray-700 mb-1">
                      Priority (higher = first)
                    </label>
                    <input
                      type="number"
                      value={editingType.priority}
                      onChange={(e) => setEditingType({ ...editingType, priority: parseInt(e.target.value) || 0 })}
                      className="w-full border border-gray-300 rounded-md px-3 py-2 text-sm focus:ring-orange-500 focus:border-orange-500"
                    />
                  </div>

                  {/* Active toggle */}
                  <div>
                    <label className="block text-sm font-medium text-gray-700 mb-1">
                      Status
                    </label>
                    <button
                      type="button"
                      onClick={() => setEditingType({ ...editingType, is_active: !editingType.is_active })}
                      className={`flex items-center gap-2 px-3 py-2 rounded-md border ${
                        editingType.is_active
                          ? 'bg-green-50 border-green-200 text-green-700'
                          : 'bg-gray-50 border-gray-200 text-gray-500'
                      }`}
                    >
                      {editingType.is_active ? (
                        <>
                          <ToggleRight className="h-5 w-5" />
                          Active
                        </>
                      ) : (
                        <>
                          <ToggleLeft className="h-5 w-5" />
                          Inactive
                        </>
                      )}
                    </button>
                  </div>
                </div>
              </>
            )}

            {activeTab === 'extraction' && (
              <>
                {/* Extraction prompt */}
                <div>
                  <label className="block text-sm font-medium text-gray-700 mb-1">
                    Extraction Prompt *
                  </label>
                  <textarea
                    value={editingType.extraction_prompt}
                    onChange={(e) => setEditingType({ ...editingType, extraction_prompt: e.target.value })}
                    placeholder={`Analyze the following file and extract:

{{code_snippet}}

Based on the code above, provide the following fields in JSON format:`}
                    rows={8}
                    className="w-full font-mono text-sm border border-gray-300 rounded-md px-3 py-2 focus:ring-orange-500 focus:border-orange-500"
                  />
                  <div className="mt-2 p-2 bg-gray-50 border border-gray-200 rounded text-xs">
                    <p className="font-medium text-gray-700 mb-1">Available Placeholders:</p>
                    <ul className="space-y-1 text-gray-600">
                      <li><code className="bg-gray-200 px-1 rounded">{'{{code_snippet}}'}</code> - File content</li>
                      <li><code className="bg-gray-200 px-1 rounded">{'{{file_path}}'}</code> - Full file path</li>
                      <li><code className="bg-gray-200 px-1 rounded">{'{{file_name}}'}</code> - File name only</li>
                      <li><code className="bg-gray-200 px-1 rounded">{'{{file_extension}}'}</code> - File extension</li>
                    </ul>
                  </div>
                </div>

                {/* Output fields */}
                <div>
                  <label className="block text-sm font-medium text-gray-700 mb-2">
                    Output Fields *
                  </label>
                  <OutputFieldsBuilder
                    fields={editingType.output_fields}
                    onChange={handleOutputFieldsChange}
                  />
                </div>

                {/* Example output preview */}
                {editingType.output_fields.length > 0 && (
                  <div className="bg-white border border-gray-200 rounded-md p-3">
                    <p className="text-xs font-medium text-gray-500 mb-2">Example Output Structure:</p>
                    <pre className="text-xs font-mono text-gray-600 overflow-x-auto">
{JSON.stringify(
  editingType.output_fields.reduce((acc, field) => {
    let value: unknown
    switch (typeof field.field_type === 'string' ? field.field_type : 'object') {
      case 'string': value = field.description || 'string value'; break
      case 'integer': value = 0; break
      case 'float': value = 3.14; break
      case 'boolean': value = true; break
      case 'string_array': value = ['item1', 'item2']; break
      case 'integer_array': value = [1, 2, 3]; break
      case 'object_array': value = [{ key: 'value' }]; break
      case 'object': value = {}; break
      default: value = null
    }
    return { ...acc, [field.name]: value }
  }, {}),
  null,
  2
)}
                    </pre>
                  </div>
                )}
              </>
            )}

            {activeTab === 'edges' && (
              <>
                <p className="text-sm text-gray-500 mb-4">
                  Define rules to create edges from extracted data to existing graph nodes.
                  Each edge rule maps an output field to a relationship type and target node type.
                </p>
                <EdgeRuleBuilder
                  rules={editingType.edge_rules}
                  outputFields={editingType.output_fields}
                  onChange={handleEdgeRulesChange}
                  dynamicNodeTypes={existingTypes.map(t => t.target_node_type).filter(Boolean)}
                />
              </>
            )}
          </div>
        </div>
      </div>

      {/* Actions */}
      <div className="flex items-center justify-end gap-2 pt-4 border-t mt-4">
        <Button variant="outline" onClick={onClose}>
          <X className="h-4 w-4 mr-1" />
          Cancel
        </Button>
        <Button onClick={handleSave} loading={isSaving}>
          <Save className="h-4 w-4 mr-1" />
          Save Type
        </Button>
      </div>
    </Modal>
  )
}
