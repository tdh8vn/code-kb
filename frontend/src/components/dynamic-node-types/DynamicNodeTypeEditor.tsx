// P9-029: DynamicNodeTypeEditor - Editor for dynamic node type definitions
import { useState, useCallback, useEffect } from 'react'
import {
  Plus,
  Trash2,
  Edit2,
  Save,
  X,
  ToggleLeft,
  ToggleRight,
  AlertCircle,
  Eye,
  Layers,
} from 'lucide-react'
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

interface DynamicNodeTypeEditorProps {
  projectId: string
  onTypesChange?: () => void
}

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

export function DynamicNodeTypeEditor({
  projectId,
  onTypesChange,
}: DynamicNodeTypeEditorProps) {
  const [types, setTypes] = useState<DynamicNodeType[]>([])
  const [isLoading, setIsLoading] = useState(true)
  const [error, setError] = useState<string | null>(null)
  const [editingType, setEditingType] = useState<EditingType | null>(null)
  const [isSaving, setIsSaving] = useState(false)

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

  // Load types
  const loadTypes = useCallback(async () => {
    setIsLoading(true)
    setError(null)
    try {
      const data = await dynamicNodeTypesApi.list(projectId)
      setTypes(data)
    } catch (err: any) {
      setError(err.message || 'Failed to load dynamic node types')
    } finally {
      setIsLoading(false)
    }
  }, [projectId])

  useEffect(() => {
    loadTypes()
  }, [loadTypes])

  // Save type (create or update)
  const handleSave = async () => {
    if (!editingType) return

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

      setEditingType(null)
      setPreviewResult(null)
      await loadTypes()
      onTypesChange?.()
    } catch (err: any) {
      setError(err.message || 'Failed to save dynamic node type')
    } finally {
      setIsSaving(false)
    }
  }

  // Delete type
  const handleDelete = async (typeId: string) => {
    if (!confirm('Are you sure you want to delete this dynamic node type?')) return

    try {
      await dynamicNodeTypesApi.delete(projectId, typeId)
      await loadTypes()
      onTypesChange?.()
    } catch (err: any) {
      setError(err.message || 'Failed to delete type')
    }
  }

  // Toggle type active status
  const handleToggle = async (typeId: string) => {
    try {
      await dynamicNodeTypesApi.toggle(projectId, typeId)
      await loadTypes()
      onTypesChange?.()
    } catch (err: any) {
      setError(err.message || 'Failed to toggle type')
    }
  }

  // Add file pattern
  const handleAddPattern = () => {
    if (!editingType || !patternInput.trim()) return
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
  }

  // Remove file pattern
  const handleRemovePattern = (index: number) => {
    if (!editingType) return
    const newPatterns = editingType.file_patterns.filter((_, i) => i !== index)
    setEditingType({ ...editingType, file_patterns: newPatterns })
    setPreviewResult(null)
  }

  // Preview matching files
  const handlePreview = async () => {
    if (!editingType || editingType.file_patterns.length === 0) {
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
    } catch (err: any) {
      setError(err.message || 'Failed to preview matches')
    } finally {
      setPreviewLoading(false)
    }
  }

  // Edit existing type
  const handleEdit = (nodeType: DynamicNodeType) => {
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
    setPatternInput('')
    setPreviewResult(null)
    setActiveTab('basic')
    setError(null)
  }

  // Add new type
  const handleAddNew = () => {
    setEditingType({ ...DEFAULT_TYPE })
    setPatternInput('')
    setPreviewResult(null)
    setActiveTab('basic')
    setError(null)
  }

  // Update output fields
  const handleOutputFieldsChange = (fields: OutputFieldDef[]) => {
    if (!editingType) return
    setEditingType({ ...editingType, output_fields: fields })
  }

  // Update edge rules
  const handleEdgeRulesChange = (rules: EdgeRule[]) => {
    if (!editingType) return
    setEditingType({ ...editingType, edge_rules: rules })
  }

  return (
    <div className="space-y-4">
      {/* Header */}
      <div className="flex items-center justify-between">
        <div className="flex items-center gap-2">
          <Layers className="h-5 w-5 text-purple-600" />
          <h3 className="text-lg font-medium text-gray-900">Dynamic Node Types</h3>
        </div>
        <Button onClick={handleAddNew} disabled={!!editingType}>
          <Plus className="h-4 w-4 mr-1" />
          Add Type
        </Button>
      </div>

      {/* Description */}
      <p className="text-sm text-gray-500">
        Define rules to extract structured data from non-indexed files (HTML, JSP, config files, etc.)
        using LLM. Extracted data creates new graph nodes and edges.
      </p>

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

      {/* Edit form */}
      {editingType && (
        <div className="border border-purple-200 bg-purple-50 rounded-lg overflow-hidden">
          {/* Form header */}
          <div className="px-4 py-3 bg-purple-100 border-b border-purple-200">
            <h4 className="font-medium text-purple-900">
              {editingType.id ? 'Edit Dynamic Node Type' : 'New Dynamic Node Type'}
            </h4>
          </div>

          {/* Tab navigation */}
          <div className="border-b border-purple-200 bg-white">
            <nav className="flex">
              <button
                onClick={() => setActiveTab('basic')}
                className={`px-4 py-2 text-sm font-medium border-b-2 ${
                  activeTab === 'basic'
                    ? 'border-purple-600 text-purple-600'
                    : 'border-transparent text-gray-500 hover:text-gray-700'
                }`}
              >
                Basic Info
              </button>
              <button
                onClick={() => setActiveTab('extraction')}
                className={`px-4 py-2 text-sm font-medium border-b-2 ${
                  activeTab === 'extraction'
                    ? 'border-purple-600 text-purple-600'
                    : 'border-transparent text-gray-500 hover:text-gray-700'
                }`}
              >
                Extraction
              </button>
              <button
                onClick={() => setActiveTab('edges')}
                className={`px-4 py-2 text-sm font-medium border-b-2 ${
                  activeTab === 'edges'
                    ? 'border-purple-600 text-purple-600'
                    : 'border-transparent text-gray-500 hover:text-gray-700'
                }`}
              >
                Edge Rules
              </button>
            </nav>
          </div>

          {/* Tab content */}
          <div className="p-4 space-y-4">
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
                      className="w-full border border-gray-300 rounded-md px-3 py-2 text-sm focus:ring-purple-500 focus:border-purple-500"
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
                      className="w-full border border-gray-300 rounded-md px-3 py-2 text-sm focus:ring-purple-500 focus:border-purple-500"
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
                    className="w-full border border-gray-300 rounded-md px-3 py-2 text-sm focus:ring-purple-500 focus:border-purple-500"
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
                      className="flex-1 font-mono border border-gray-300 rounded-md px-3 py-2 text-sm focus:ring-purple-500 focus:border-purple-500"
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
                          className="inline-flex items-center gap-1 px-2 py-1 bg-purple-100 text-purple-700 rounded text-sm font-mono"
                        >
                          {pattern}
                          <button
                            onClick={() => handleRemovePattern(index)}
                            className="text-purple-500 hover:text-purple-700"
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
                      className="w-full border border-gray-300 rounded-md px-3 py-2 text-sm focus:ring-purple-500 focus:border-purple-500"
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
                    className="w-full font-mono text-sm border border-gray-300 rounded-md px-3 py-2 focus:ring-purple-500 focus:border-purple-500"
                  />
                  <div className="mt-2 p-2 bg-gray-50 border border-gray-200 rounded text-xs">
                    <p className="font-medium text-gray-700 mb-1">Available Placeholders:</p>
                    <ul className="space-y-1 text-gray-600">
                      <li><code className="bg-gray-200 px-1 rounded">{'{{code_snippet}}'}</code> - File content (use to control where code appears in prompt)</li>
                      <li><code className="bg-gray-200 px-1 rounded">{'{{file_path}}'}</code> - Full file path</li>
                      <li><code className="bg-gray-200 px-1 rounded">{'{{file_name}}'}</code> - File name only</li>
                      <li><code className="bg-gray-200 px-1 rounded">{'{{file_extension}}'}</code> - File extension</li>
                    </ul>
                    <p className="mt-2 text-gray-500">
                      If <code className="bg-gray-200 px-1 rounded">{'{{code_snippet}}'}</code> is not included, the file content will be appended at the end of the prompt.
                    </p>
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
    let value: any
    switch (field.field_type) {
      case 'string': value = field.description || 'string value'; break
      case 'integer': value = 0; break
      case 'boolean': value = true; break
      case 'string_array': value = ['item1', 'item2']; break
      case 'object': value = {}; break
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
                  dynamicNodeTypes={types.map(t => t.target_node_type).filter(Boolean)}
                />
              </>
            )}
          </div>

          {/* Form actions */}
          <div className="px-4 py-3 bg-purple-100 border-t border-purple-200 flex items-center gap-2">
            <Button onClick={handleSave} loading={isSaving}>
              <Save className="h-4 w-4 mr-1" />
              Save Type
            </Button>
            <Button variant="outline" onClick={() => {
              setEditingType(null)
              setPreviewResult(null)
            }}>
              <X className="h-4 w-4 mr-1" />
              Cancel
            </Button>
          </div>
        </div>
      )}

      {/* Types list */}
      <div className="border border-gray-200 rounded-lg overflow-hidden">
        {isLoading ? (
          <div className="p-8 text-center text-gray-500">Loading dynamic node types...</div>
        ) : types.length === 0 ? (
          <div className="p-8 text-center text-gray-500">
            <Layers className="h-8 w-8 mx-auto mb-2 opacity-50" />
            <p>No dynamic node types defined yet.</p>
            <p className="text-sm">Click "Add Type" to create your first type definition.</p>
          </div>
        ) : (
          <table className="w-full text-sm">
            <thead className="bg-gray-50 border-b border-gray-200">
              <tr>
                <th className="px-4 py-3 text-left font-medium text-gray-600">Rule</th>
                <th className="px-4 py-3 text-left font-medium text-gray-600">Target Type</th>
                <th className="px-4 py-3 text-left font-medium text-gray-600">Patterns</th>
                <th className="px-4 py-3 text-center font-medium text-gray-600">Fields</th>
                <th className="px-4 py-3 text-center font-medium text-gray-600">Edges</th>
                <th className="px-4 py-3 text-center font-medium text-gray-600">Priority</th>
                <th className="px-4 py-3 text-center font-medium text-gray-600">Active</th>
                <th className="px-4 py-3 text-right font-medium text-gray-600">Actions</th>
              </tr>
            </thead>
            <tbody className="divide-y divide-gray-200">
              {types.map((nodeType) => (
                <tr key={nodeType.id} className={!nodeType.is_active ? 'bg-gray-50 opacity-60' : ''}>
                  <td className="px-4 py-3">
                    <div className="font-medium text-gray-900">{nodeType.rule_name}</div>
                    {nodeType.description && (
                      <div className="text-xs text-gray-500 truncate max-w-xs">
                        {nodeType.description}
                      </div>
                    )}
                  </td>
                  <td className="px-4 py-3">
                    <span className="inline-flex px-2 py-0.5 rounded text-xs font-medium bg-purple-100 text-purple-700">
                      {nodeType.target_node_type}
                    </span>
                  </td>
                  <td className="px-4 py-3">
                    <div className="flex flex-wrap gap-1">
                      {nodeType.file_patterns.slice(0, 3).map((p, i) => (
                        <code key={i} className="text-xs bg-gray-100 px-1 rounded">
                          {p}
                        </code>
                      ))}
                      {nodeType.file_patterns.length > 3 && (
                        <span className="text-xs text-gray-400">
                          +{nodeType.file_patterns.length - 3}
                        </span>
                      )}
                    </div>
                  </td>
                  <td className="px-4 py-3 text-center font-mono text-xs">
                    {nodeType.output_fields.length}
                  </td>
                  <td className="px-4 py-3 text-center font-mono text-xs">
                    {nodeType.edge_rules.length}
                  </td>
                  <td className="px-4 py-3 text-center font-mono">{nodeType.priority}</td>
                  <td className="px-4 py-3 text-center">
                    <button
                      onClick={() => handleToggle(nodeType.id)}
                      className="text-gray-500 hover:text-gray-700"
                    >
                      {nodeType.is_active ? (
                        <ToggleRight className="h-5 w-5 text-green-600" />
                      ) : (
                        <ToggleLeft className="h-5 w-5 text-gray-400" />
                      )}
                    </button>
                  </td>
                  <td className="px-4 py-3 text-right">
                    <div className="flex items-center justify-end gap-1">
                      <button
                        onClick={() => handleEdit(nodeType)}
                        className="p-1 text-gray-500 hover:text-purple-600"
                        title="Edit"
                      >
                        <Edit2 className="h-4 w-4" />
                      </button>
                      <button
                        onClick={() => handleDelete(nodeType.id)}
                        className="p-1 text-gray-500 hover:text-red-600"
                        title="Delete"
                      >
                        <Trash2 className="h-4 w-4" />
                      </button>
                    </div>
                  </td>
                </tr>
              ))}
            </tbody>
          </table>
        )}
      </div>

      {/* Help text */}
      <div className="bg-gray-50 border border-gray-200 rounded-lg p-3 text-sm text-gray-600">
        <strong>How Dynamic Node Types Work:</strong>
        <ol className="mt-1 space-y-1 list-decimal list-inside">
          <li>Files matching your patterns are processed during enrichment</li>
          <li>LLM extracts data based on your prompt and output field definitions</li>
          <li>New nodes are created in the graph with extracted data</li>
          <li>Edge rules create relationships to existing code entities</li>
        </ol>
      </div>
    </div>
  )
}
