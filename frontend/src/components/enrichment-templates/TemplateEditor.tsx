// P7-036: TemplateEditor - Edit enrichment templates (JSON/Visual mode)
// P9-030: Added output_fields and edge_rules for edge creation
// P9-040: Dynamic classification values from project configuration
import { useState, useEffect } from 'react'
import { Button } from '@/components/ui/Button'
import { Input } from '@/components/ui/Input'
import { FieldDefinitionBuilder } from './FieldDefinitionBuilder'
import { TemplatePreviewPanel } from './TemplatePreviewPanel'
import { OutputFieldsBuilder } from '@/components/dynamic-node-types/OutputFieldsBuilder'
import { EdgeRuleBuilder } from '@/components/dynamic-node-types/EdgeRuleBuilder'
import type {
  EnrichmentTemplate,
  FieldDefinition,
  EnrichmentEntityType,
  OutputFieldDef,
  EdgeRule,
} from '@/types/enrichment-template'

interface TemplateEditorProps {
  template?: EnrichmentTemplate
  entityType?: EnrichmentEntityType
  onSave: (data: TemplateFormData) => Promise<void>
  onCancel: () => void
  isLoading?: boolean
  /** P9-040: Dynamic classification values from project classification templates */
  availableClassifications?: Record<string, string[]>
  /** Dynamic node types for edge rule builder suggestions */
  dynamicNodeTypes?: string[]
}

export interface TemplateFormData {
  entity_type: string // Can be EnrichmentEntityType or dynamic node type
  template_name: string
  template_version: string
  system_prompt?: string
  prompt_template: string
  required_fields: FieldDefinition[]
  custom_fields?: FieldDefinition[]
  /** P9-030: Additional output fields for edge creation */
  output_fields?: OutputFieldDef[]
  /** P9-030: Edge creation rules */
  edge_rules?: EdgeRule[]
  /** P9-031: Priority for template ordering (higher = higher priority) */
  priority?: number
  /** P9-040: Node classifications this template applies to (Two-Step Enrichment) */
  node_classifications?: string[]
  /** Whether to override existing enriched data when running enrichment (default: false) */
  override_existing?: boolean
}

type EditorMode = 'visual' | 'json' | 'preview'

export function TemplateEditor({
  template,
  entityType = 'Class',
  onSave,
  onCancel,
  isLoading = false,
  availableClassifications,
  dynamicNodeTypes = [],
}: TemplateEditorProps) {
  const [mode, setMode] = useState<EditorMode>('visual')
  const [formData, setFormData] = useState<TemplateFormData>({
    entity_type: template?.entity_type as EnrichmentEntityType || entityType,
    template_name: template?.template_name || '',
    template_version: template?.template_version || '1.0',
    system_prompt: template?.system_prompt || '',
    prompt_template: template?.prompt_template || getDefaultPromptTemplate(entityType),
    required_fields: template?.required_fields || [],
    custom_fields: template?.custom_fields || [],
    output_fields: template?.output_fields || [],
    edge_rules: template?.edge_rules || [],
    priority: template?.priority ?? 50, // P9-031: default 50
    node_classifications: template?.node_classifications || [], // P9-040
    override_existing: template?.override_existing ?? false, // default: false
  })
  const [jsonValue, setJsonValue] = useState('')
  const [jsonError, setJsonError] = useState<string | null>(null)

  // Sync JSON when switching modes
  useEffect(() => {
    if (mode === 'json') {
      setJsonValue(JSON.stringify(formData, null, 2))
      setJsonError(null)
    }
  }, [mode])

  const handleJsonChange = (value: string) => {
    setJsonValue(value)
    try {
      const parsed = JSON.parse(value) as TemplateFormData
      setFormData(parsed)
      setJsonError(null)
    } catch (e) {
      setJsonError('Invalid JSON format')
    }
  }

  const handleSubmit = async (e: React.FormEvent) => {
    e.preventDefault()
    await onSave(formData)
  }

  const isEditing = !!template

  return (
    <form onSubmit={handleSubmit} className="space-y-6">
      {/* Mode Tabs */}
      <div className="border-b border-gray-200 dark:border-gray-700">
        <nav className="flex -mb-px">
          {(['visual', 'json', 'preview'] as EditorMode[]).map((m) => (
            <button
              key={m}
              type="button"
              onClick={() => setMode(m)}
              className={`px-4 py-2 text-sm font-medium border-b-2 transition-colors ${
                mode === m
                  ? 'border-blue-500 text-blue-600 dark:text-blue-400'
                  : 'border-transparent text-gray-500 hover:text-gray-700 dark:text-gray-400'
              }`}
            >
              {m === 'visual' && 'Visual Editor'}
              {m === 'json' && 'JSON Editor'}
              {m === 'preview' && 'Preview'}
            </button>
          ))}
        </nav>
      </div>

      {/* Visual Editor Mode */}
      {mode === 'visual' && (
        <div className="space-y-6">
          {/* Basic Info */}
          <div className="grid grid-cols-4 gap-4">
            <div>
              <label className="block text-sm font-medium text-gray-700 dark:text-gray-300 mb-1">
                Template Name *
              </label>
              <Input
                value={formData.template_name}
                onChange={(e) => setFormData({ ...formData, template_name: e.target.value })}
                placeholder="My Custom Template"
                required
              />
            </div>
            <div>
              <label className="block text-sm font-medium text-gray-700 dark:text-gray-300 mb-1">
                Entity Type
              </label>
              <select
                value={formData.entity_type}
                onChange={(e) => setFormData({ ...formData, entity_type: e.target.value })}
                disabled={isEditing}
                className="w-full px-3 py-2 border border-gray-300 dark:border-gray-600 rounded-md bg-white dark:bg-gray-800 disabled:opacity-50"
              >
                <optgroup label="System Types">
                  <option value="Class">Class</option>
                  <option value="Method">Method</option>
                  <option value="Module">Module</option>
                  <option value="File">File</option>
                </optgroup>
                {dynamicNodeTypes.length > 0 && (
                  <optgroup label="Dynamic Node Types">
                    {dynamicNodeTypes.map((nodeType) => (
                      <option key={nodeType} value={nodeType}>{nodeType}</option>
                    ))}
                  </optgroup>
                )}
              </select>
            </div>
            <div>
              <label className="block text-sm font-medium text-gray-700 dark:text-gray-300 mb-1">
                Version
              </label>
              <Input
                value={formData.template_version}
                onChange={(e) => setFormData({ ...formData, template_version: e.target.value })}
                placeholder="1.0"
              />
            </div>
            <div>
              <label className="block text-sm font-medium text-gray-700 dark:text-gray-300 mb-1">
                Priority
              </label>
              <Input
                type="number"
                value={formData.priority ?? 50}
                onChange={(e) => setFormData({ ...formData, priority: parseInt(e.target.value, 10) || 50 })}
                placeholder="50"
                min={0}
                max={100}
              />
              <p className="mt-1 text-xs text-gray-500">Higher = higher priority</p>
            </div>
          </div>

          {/* Override Existing Checkbox */}
          <div className="flex items-center gap-3 p-4 bg-amber-50 dark:bg-amber-900/20 border border-amber-200 dark:border-amber-800 rounded-lg">
            <input
              type="checkbox"
              id="override_existing"
              checked={formData.override_existing ?? false}
              onChange={(e) => setFormData({ ...formData, override_existing: e.target.checked })}
              className="h-4 w-4 text-amber-600 border-gray-300 rounded focus:ring-amber-500"
            />
            <div>
              <label htmlFor="override_existing" className="text-sm font-medium text-gray-700 dark:text-gray-300 cursor-pointer">
                Override existing enrichment data
              </label>
              <p className="text-xs text-gray-500 dark:text-gray-400 mt-0.5">
                When enabled, nodes that have already been enriched will be re-enriched using this template.
                When disabled (default), only non-enriched nodes will be processed.
              </p>
            </div>
          </div>

          {/* P9-040: Node Classifications (Two-Step Enrichment) */}
          <NodeClassificationsInput
            value={formData.node_classifications || []}
            onChange={(values) => setFormData({ ...formData, node_classifications: values })}
            availableClassifications={availableClassifications}
            entityType={formData.entity_type}
          />

          {/* System Prompt */}
          <div>
            <label className="block text-sm font-medium text-gray-700 dark:text-gray-300 mb-1">
              System Prompt (Optional)
            </label>
            <textarea
              value={formData.system_prompt || ''}
              onChange={(e) => setFormData({ ...formData, system_prompt: e.target.value })}
              placeholder="Override the project system prompt for this template..."
              rows={3}
              className="w-full px-3 py-2 border border-gray-300 dark:border-gray-600 rounded-md bg-white dark:bg-gray-800 resize-y"
            />
            <p className="mt-1 text-xs text-gray-500">
              Leave empty to use the project's default system prompt.
            </p>
          </div>

          {/* Prompt Template */}
          <div>
            <label className="block text-sm font-medium text-gray-700 dark:text-gray-300 mb-1">
              Prompt Template *
            </label>
            <textarea
              value={formData.prompt_template}
              onChange={(e) => setFormData({ ...formData, prompt_template: e.target.value })}
              placeholder="Analyze the following {{entity_type}}..."
              rows={8}
              className="w-full px-3 py-2 border border-gray-300 dark:border-gray-600 rounded-md bg-white dark:bg-gray-800 font-mono text-sm resize-y"
              required
            />
            <p className="mt-1 text-xs text-gray-500">
              Available placeholders: {'{{entity_name}}'}, {'{{entity_type}}'}, {'{{qualified_name}}'},
              {'{{file_path}}'}, {'{{language}}'}, {'{{source_code}}'}, {'{{docstring}}'},
              {'{{extends}}'}, {'{{implements}}'}, {'{{node_classifications}}'}
            </p>
          </div>

          {/* Required Fields */}
          <div>
            <h3 className="text-sm font-medium text-gray-700 dark:text-gray-300 mb-3">
              Required Fields
            </h3>
            <FieldDefinitionBuilder
              fields={formData.required_fields}
              onChange={(fields) => setFormData({ ...formData, required_fields: fields })}
            />
          </div>

          {/* Custom Fields */}
          <div>
            <h3 className="text-sm font-medium text-gray-700 dark:text-gray-300 mb-3">
              Custom Fields (Optional)
            </h3>
            <FieldDefinitionBuilder
              fields={formData.custom_fields || []}
              onChange={(fields) => setFormData({ ...formData, custom_fields: fields })}
            />
          </div>

          {/* P9-030: Output Fields for Edge Creation */}
          <div className="border-t border-gray-200 dark:border-gray-700 pt-6 mt-6">
            <h3 className="text-sm font-medium text-gray-700 dark:text-gray-300 mb-2">
              Output Fields for Edge Creation (Optional)
            </h3>
            <p className="text-xs text-gray-500 mb-3">
              Define additional fields to extract that will be used for creating edges to other nodes.
              These fields should return identifiers (qualified names, file paths, etc.) of related entities.
            </p>
            <OutputFieldsBuilder
              fields={formData.output_fields || []}
              onChange={(fields) => setFormData({ ...formData, output_fields: fields })}
            />
          </div>

          {/* P9-030: Edge Rules */}
          <div className="border-t border-gray-200 dark:border-gray-700 pt-6 mt-6">
            <h3 className="text-sm font-medium text-gray-700 dark:text-gray-300 mb-2">
              Edge Creation Rules (Optional)
            </h3>
            <p className="text-xs text-gray-500 mb-3">
              Define rules for creating edges from extracted output fields to existing nodes in the graph.
            </p>
            <EdgeRuleBuilder
              rules={formData.edge_rules || []}
              outputFields={formData.output_fields || []}
              onChange={(rules) => setFormData({ ...formData, edge_rules: rules })}
              dynamicNodeTypes={dynamicNodeTypes}
            />
          </div>
        </div>
      )}

      {/* JSON Editor Mode */}
      {mode === 'json' && (
        <div className="space-y-4">
          <textarea
            value={jsonValue}
            onChange={(e) => handleJsonChange(e.target.value)}
            rows={30}
            className={`w-full px-3 py-2 border rounded-md font-mono text-sm bg-gray-900 text-green-400 resize-y ${
              jsonError ? 'border-red-500' : 'border-gray-600'
            }`}
            spellCheck={false}
          />
          {jsonError && (
            <p className="text-sm text-red-500">{jsonError}</p>
          )}
        </div>
      )}

      {/* Preview Mode */}
      {mode === 'preview' && (
        <TemplatePreviewPanel template={formData} />
      )}

      {/* Actions */}
      <div className="flex justify-end gap-3 pt-4 border-t border-gray-200 dark:border-gray-700">
        <Button type="button" variant="ghost" onClick={onCancel} disabled={isLoading}>
          Cancel
        </Button>
        <Button
          type="submit"
          disabled={isLoading || !formData.template_name || !formData.prompt_template}
        >
          {isLoading ? 'Saving...' : isEditing ? 'Update Template' : 'Create Template'}
        </Button>
      </div>
    </form>
  )
}

// P9-040: Node Classifications Input Component
interface NodeClassificationsInputProps {
  value: string[]
  onChange: (values: string[]) => void
  /** Dynamic classification values from project configuration */
  availableClassifications?: Record<string, string[]>
  /** Current entity type for filtering suggestions */
  entityType?: string
}

// Fallback classification values (used only when no dynamic values are available)
const FALLBACK_CLASSIFICATIONS = [
  'Entity', 'DTO', 'Service', 'Controller', 'Repository', 'View',
  'BatchJob', 'Exception', 'Config', 'Utility', 'Factory', 'Mapper',
  'Validator', 'Client', 'APIHandler', 'EventHandler', 'CRUD',
  'BusinessLogic', 'Getter', 'Setter', 'Constructor', 'Callback',
  'Lifecycle', 'Unknown'
]

function NodeClassificationsInput({
  value,
  onChange,
  availableClassifications,
  entityType
}: NodeClassificationsInputProps) {
  const [inputValue, setInputValue] = useState('')
  const [showSuggestions, setShowSuggestions] = useState(false)

  // Get suggestions: prefer dynamic values, fallback to hardcoded
  const getDynamicSuggestions = (): string[] => {
    if (availableClassifications) {
      // If entity type is specified, get classifications for that type
      if (entityType && availableClassifications[entityType]) {
        return availableClassifications[entityType]
      }
      // Otherwise, merge all available classifications
      const allValues = Object.values(availableClassifications).flat()
      return [...new Set(allValues)]
    }
    // Fallback to hardcoded values only if no dynamic values available
    return FALLBACK_CLASSIFICATIONS
  }

  const allSuggestions = getDynamicSuggestions()
  const filteredSuggestions = allSuggestions.filter(
    s => !value.includes(s) && s.toLowerCase().includes(inputValue.toLowerCase())
  )

  const handleAdd = (classification: string) => {
    if (classification.trim() && !value.includes(classification.trim())) {
      onChange([...value, classification.trim()])
      setInputValue('')
      setShowSuggestions(false)
    }
  }

  const handleRemove = (classification: string) => {
    onChange(value.filter(v => v !== classification))
  }

  const hasProjectClassifications = availableClassifications && Object.keys(availableClassifications).length > 0

  return (
    <div>
      <label className="block text-sm font-medium text-gray-700 dark:text-gray-300 mb-1">
        Applies to Classifications (Optional)
      </label>
      <p className="text-xs text-gray-500 mb-2">
        Limit this template to nodes with specific classifications from Step 1.
        Leave empty to apply to all classifications.
        {hasProjectClassifications && (
          <span className="text-green-600 dark:text-green-400 ml-1">
            (Using project's classification templates)
          </span>
        )}
      </p>
      <div className="flex flex-wrap gap-2 mb-2">
        {value.map((classification) => (
          <span
            key={classification}
            className="inline-flex items-center gap-1 px-2 py-1 bg-purple-100 text-purple-700 dark:bg-purple-900 dark:text-purple-300 rounded-md text-sm"
          >
            {classification}
            <button
              type="button"
              onClick={() => handleRemove(classification)}
              className="hover:text-purple-900 dark:hover:text-purple-100"
            >
              ×
            </button>
          </span>
        ))}
      </div>
      <div className="relative">
        <div className="flex gap-2">
          <Input
            value={inputValue}
            onChange={(e) => {
              setInputValue(e.target.value)
              setShowSuggestions(true)
            }}
            onFocus={() => setShowSuggestions(true)}
            onBlur={() => setTimeout(() => setShowSuggestions(false), 200)}
            onKeyPress={(e) => {
              if (e.key === 'Enter') {
                e.preventDefault()
                handleAdd(inputValue)
              }
            }}
            placeholder="Add classification (e.g., Entity, Service, APIHandler)"
            className="flex-1"
          />
          <Button
            type="button"
            variant="outline"
            onClick={() => handleAdd(inputValue)}
            disabled={!inputValue.trim()}
          >
            Add
          </Button>
        </div>
        {showSuggestions && filteredSuggestions.length > 0 && inputValue && (
          <div className="absolute z-10 w-full mt-1 bg-white dark:bg-gray-800 border border-gray-200 dark:border-gray-700 rounded-md shadow-lg max-h-48 overflow-y-auto">
            {filteredSuggestions.slice(0, 10).map((suggestion) => (
              <button
                key={suggestion}
                type="button"
                className="w-full px-3 py-2 text-left text-sm hover:bg-gray-100 dark:hover:bg-gray-700"
                onMouseDown={() => handleAdd(suggestion)}
              >
                {suggestion}
              </button>
            ))}
          </div>
        )}
      </div>
    </div>
  )
}

// Default prompt template by entity type
function getDefaultPromptTemplate(entityType: string): string {
  const templates: Record<string, string> = {
    Class: `Analyze the following {{entity_type}} and extract the requested information.

**Class Name:** {{entity_name}}
**Qualified Name:** {{qualified_name}}
**File:** {{file_path}}
**Language:** {{language}}

**Source Code:**
\`\`\`{{language}}
{{source_code}}
\`\`\`

{{#if docstring}}
**Documentation:**
{{docstring}}
{{/if}}

Based on the code above, provide the following information:`,
    Method: `Analyze the following {{entity_type}} and extract the requested information.

**Method Name:** {{entity_name}}
**Qualified Name:** {{qualified_name}}
**File:** {{file_path}}
**Language:** {{language}}

**Source Code:**
\`\`\`{{language}}
{{source_code}}
\`\`\`

{{#if docstring}}
**Documentation:**
{{docstring}}
{{/if}}

Based on the code above, provide the following information:`,
    Module: `Analyze the following {{entity_type}} and extract the requested information.

**Module Name:** {{entity_name}}
**Qualified Name:** {{qualified_name}}
**File:** {{file_path}}
**Language:** {{language}}

**Exports and Definitions:**
{{source_code}}

Based on the module structure above, provide the following information:`,
    File: `Analyze the following file and extract the requested information.

**File Name:** {{entity_name}}
**File Path:** {{file_path}}
**Language:** {{language}}

**File Content:**
\`\`\`{{language}}
{{source_code}}
\`\`\`

Based on the file content above, provide the following information:`,
  }

  // Return specific template if exists, otherwise return generic template for dynamic node types
  return templates[entityType] || `Analyze the following {{entity_type}} node and extract the requested information.

**Node Name:** {{entity_name}}
**Qualified Name:** {{qualified_name}}
**File:** {{file_path}}
**Language:** {{language}}

**Content:**
\`\`\`{{language}}
{{source_code}}
\`\`\`

{{#if properties}}
**Properties:**
{{properties}}
{{/if}}

Based on the content above, provide the following information:`
}

export default TemplateEditor
