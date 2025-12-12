// P9-029: OutputFieldsBuilder - Builder for output field definitions
// P9-033: Updated to support new field types (float, integer_array, object_array)
import { useState } from 'react'
import { Plus, Trash2, GripVertical, AlertCircle, FileJson, X } from 'lucide-react'
import { Button } from '@/components/ui/Button'
import type { OutputFieldDef, OutputFieldType, SimpleOutputFieldType } from '@/types/dynamic-node-type'
import { getFieldTypeDisplayName, hasSchema, getNestedFields } from '@/types/dynamic-node-type'

interface OutputFieldsBuilderProps {
  fields: OutputFieldDef[]
  onChange: (fields: OutputFieldDef[]) => void
}

// Helper function to infer field type from JSON value
function inferFieldType(value: unknown): OutputFieldType {
  if (value === null || value === undefined) return 'string'
  if (typeof value === 'boolean') return 'boolean'
  if (typeof value === 'number') {
    return Number.isInteger(value) ? 'integer' : 'float' // P9-033: float support
  }
  if (Array.isArray(value)) {
    // Check if array of strings
    if (value.every(v => typeof v === 'string')) return 'string_array'
    // Check if array of integers
    if (value.every(v => typeof v === 'number' && Number.isInteger(v))) return 'integer_array'
    // Check if array of objects
    if (value.every(v => typeof v === 'object' && v !== null && !Array.isArray(v))) return 'object_array'
    return 'object' // Complex array -> object
  }
  if (typeof value === 'object') return 'object'
  return 'string'
}

// Convert JSON sample to OutputFieldDef array
function jsonSampleToFields(json: Record<string, unknown>): OutputFieldDef[] {
  return Object.entries(json).map(([key, value]) => ({
    name: key,
    field_type: inferFieldType(value),
    description: `Extracted from sample: ${JSON.stringify(value).substring(0, 50)}`,
    required: false,
  }))
}

// P9-033: Extended FIELD_TYPES with new types
const FIELD_TYPES: { value: SimpleOutputFieldType; label: string; example: string }[] = [
  { value: 'string', label: 'String', example: '"text value"' },
  { value: 'integer', label: 'Integer', example: '42' },
  { value: 'float', label: 'Float', example: '3.14' },
  { value: 'boolean', label: 'Boolean', example: 'true/false' },
  { value: 'string_array', label: 'String Array', example: '["a", "b"]' },
  { value: 'integer_array', label: 'Integer Array', example: '[1, 2, 3]' },
  { value: 'object_array', label: 'Object Array', example: '[{...}, {...}]' },
  { value: 'object', label: 'Object', example: '{ ... }' },
]

/** Get simple field type string for select dropdown */
function getSimpleFieldType(fieldType: OutputFieldType): SimpleOutputFieldType {
  if (typeof fieldType === 'string') return fieldType
  if ('object_with_schema' in fieldType) return 'object'
  if ('object_array_with_schema' in fieldType) return 'object_array'
  return 'object'
}

interface EditingField {
  index: number | null // null = new field
  name: string
  field_type: SimpleOutputFieldType  // P9-033: Use simple type for editing
  description: string
  required: boolean
}

const DEFAULT_FIELD: EditingField = {
  index: null,
  name: '',
  field_type: 'string',
  description: '',
  required: false,
}

export function OutputFieldsBuilder({ fields, onChange }: OutputFieldsBuilderProps) {
  const [editingField, setEditingField] = useState<EditingField | null>(null)
  const [error, setError] = useState<string | null>(null)
  const [showJsonImport, setShowJsonImport] = useState(false)
  const [jsonInput, setJsonInput] = useState('')
  const [jsonError, setJsonError] = useState<string | null>(null)

  // Handle JSON import
  const handleImportJson = () => {
    setJsonError(null)
    try {
      const parsed = JSON.parse(jsonInput)
      if (typeof parsed !== 'object' || parsed === null || Array.isArray(parsed)) {
        setJsonError('JSON must be an object (not array or primitive)')
        return
      }
      const newFields = jsonSampleToFields(parsed)
      if (newFields.length === 0) {
        setJsonError('No fields found in JSON sample')
        return
      }
      // Merge with existing fields, avoiding duplicates
      const existingNames = new Set(fields.map(f => f.name))
      const fieldsToAdd = newFields.filter(f => !existingNames.has(f.name))
      onChange([...fields, ...fieldsToAdd])
      setShowJsonImport(false)
      setJsonInput('')
    } catch (e) {
      setJsonError('Invalid JSON format')
    }
  }

  // Add or update field
  const handleSaveField = () => {
    if (!editingField) return

    // Validate
    if (!editingField.name.trim()) {
      setError('Field name is required')
      return
    }

    // Check for duplicate name
    const existingIndex = fields.findIndex(
      (f, i) => f.name === editingField.name.trim() && i !== editingField.index
    )
    if (existingIndex >= 0) {
      setError('A field with this name already exists')
      return
    }

    // Validate name format (alphanumeric + underscore, start with letter)
    if (!/^[a-zA-Z][a-zA-Z0-9_]*$/.test(editingField.name.trim())) {
      setError('Field name must start with a letter and contain only letters, numbers, and underscores')
      return
    }

    const newField: OutputFieldDef = {
      name: editingField.name.trim(),
      field_type: editingField.field_type,
      description: editingField.description.trim() || undefined,
      required: editingField.required,
    }

    if (editingField.index !== null) {
      // Update existing
      const newFields = [...fields]
      newFields[editingField.index] = newField
      onChange(newFields)
    } else {
      // Add new
      onChange([...fields, newField])
    }

    setEditingField(null)
    setError(null)
  }

  // Delete field
  const handleDeleteField = (index: number) => {
    onChange(fields.filter((_, i) => i !== index))
  }

  // Edit field
  const handleEditField = (index: number) => {
    const field = fields[index]
    setEditingField({
      index,
      name: field.name,
      field_type: getSimpleFieldType(field.field_type),  // P9-033: Convert to simple type
      description: field.description || '',
      required: field.required || false,
    })
    setError(null)
  }

  // Add new field
  const handleAddField = () => {
    setEditingField({ ...DEFAULT_FIELD })
    setError(null)
  }

  // Move field up/down
  const handleMoveField = (index: number, direction: 'up' | 'down') => {
    const newIndex = direction === 'up' ? index - 1 : index + 1
    if (newIndex < 0 || newIndex >= fields.length) return

    const newFields = [...fields]
    const [removed] = newFields.splice(index, 1)
    newFields.splice(newIndex, 0, removed)
    onChange(newFields)
  }

  return (
    <div className="space-y-3">
      {/* Field list */}
      {fields.length > 0 && (
        <div className="border border-gray-200 rounded-md divide-y divide-gray-200">
          {fields.map((field, index) => (
            <div
              key={index}
              className="flex items-center gap-3 px-3 py-2 hover:bg-gray-50"
            >
              {/* Drag handle (visual only for now) */}
              <div className="text-gray-300">
                <GripVertical className="h-4 w-4" />
              </div>

              {/* Field info */}
              <div className="flex-1 min-w-0">
                <div className="flex items-center gap-2">
                  <span className="font-mono text-sm font-medium text-gray-900">
                    {field.name}
                  </span>
                  <span className="text-xs px-1.5 py-0.5 rounded bg-gray-100 text-gray-600">
                    {getFieldTypeDisplayName(field.field_type)}
                  </span>
                  {hasSchema(field.field_type) && (
                    <span className="text-xs px-1.5 py-0.5 rounded bg-blue-100 text-blue-600">
                      nested ({getNestedFields(field.field_type)?.length || 0} fields)
                    </span>
                  )}
                  {field.required && (
                    <span className="text-xs px-1.5 py-0.5 rounded bg-red-100 text-red-600">
                      required
                    </span>
                  )}
                </div>
                {field.description && (
                  <p className="text-xs text-gray-500 truncate">{field.description}</p>
                )}
              </div>

              {/* Actions */}
              <div className="flex items-center gap-1">
                <button
                  onClick={() => handleMoveField(index, 'up')}
                  disabled={index === 0}
                  className="p-1 text-gray-400 hover:text-gray-600 disabled:opacity-30"
                  title="Move up"
                >
                  <svg className="h-4 w-4" viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="2">
                    <path d="M12 19V5M5 12l7-7 7 7" />
                  </svg>
                </button>
                <button
                  onClick={() => handleMoveField(index, 'down')}
                  disabled={index === fields.length - 1}
                  className="p-1 text-gray-400 hover:text-gray-600 disabled:opacity-30"
                  title="Move down"
                >
                  <svg className="h-4 w-4" viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="2">
                    <path d="M12 5v14M5 12l7 7 7-7" />
                  </svg>
                </button>
                <button
                  onClick={() => handleEditField(index)}
                  className="p-1 text-gray-400 hover:text-purple-600"
                  title="Edit"
                >
                  <svg className="h-4 w-4" viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="2">
                    <path d="M11 4H4a2 2 0 00-2 2v14a2 2 0 002 2h14a2 2 0 002-2v-7" />
                    <path d="M18.5 2.5a2.121 2.121 0 013 3L12 15l-4 1 1-4 9.5-9.5z" />
                  </svg>
                </button>
                <button
                  onClick={() => handleDeleteField(index)}
                  className="p-1 text-gray-400 hover:text-red-600"
                  title="Delete"
                >
                  <Trash2 className="h-4 w-4" />
                </button>
              </div>
            </div>
          ))}
        </div>
      )}

      {/* JSON Import form */}
      {showJsonImport && (
        <div className="border border-blue-200 bg-blue-50 rounded-md p-3 space-y-3">
          <div className="flex items-center justify-between">
            <div className="flex items-center gap-2 text-sm font-medium text-blue-700">
              <FileJson className="h-4 w-4" />
              Import from JSON Sample
            </div>
            <button
              onClick={() => {
                setShowJsonImport(false)
                setJsonInput('')
                setJsonError(null)
              }}
              className="text-blue-500 hover:text-blue-700"
            >
              <X className="h-4 w-4" />
            </button>
          </div>

          {jsonError && (
            <div className="flex items-center gap-2 text-sm text-red-600">
              <AlertCircle className="h-4 w-4" />
              {jsonError}
            </div>
          )}

          <div>
            <label className="block text-xs font-medium text-gray-600 mb-1">
              Paste JSON Sample (expected LLM output)
            </label>
            <textarea
              value={jsonInput}
              onChange={(e) => setJsonInput(e.target.value)}
              placeholder={`{
  "title": "Page Title",
  "description": "Description text",
  "form_fields": ["field1", "field2"],
  "has_validation": true,
  "field_count": 5
}`}
              rows={8}
              className="w-full font-mono text-xs border border-gray-300 rounded px-2 py-1.5 focus:ring-blue-500 focus:border-blue-500 bg-gray-900 text-green-400"
              spellCheck={false}
            />
            <p className="text-xs text-gray-500 mt-1">
              Paste a sample JSON that represents the expected output. Field types will be auto-detected.
            </p>
          </div>

          <div className="flex items-center gap-2">
            <Button size="sm" onClick={handleImportJson} disabled={!jsonInput.trim()}>
              <FileJson className="h-4 w-4 mr-1" />
              Import Fields
            </Button>
            <Button
              size="sm"
              variant="outline"
              onClick={() => {
                setShowJsonImport(false)
                setJsonInput('')
                setJsonError(null)
              }}
            >
              Cancel
            </Button>
          </div>
        </div>
      )}

      {/* Add field form */}
      {editingField ? (
        <div className="border border-purple-200 bg-white rounded-md p-3 space-y-3">
          {error && (
            <div className="flex items-center gap-2 text-sm text-red-600">
              <AlertCircle className="h-4 w-4" />
              {error}
            </div>
          )}

          <div className="grid grid-cols-2 gap-3">
            {/* Field name */}
            <div>
              <label className="block text-xs font-medium text-gray-600 mb-1">
                Field Name *
              </label>
              <input
                type="text"
                value={editingField.name}
                onChange={(e) => setEditingField({ ...editingField, name: e.target.value })}
                placeholder="e.g., java_imports"
                className="w-full font-mono border border-gray-300 rounded px-2 py-1.5 text-sm focus:ring-purple-500 focus:border-purple-500"
              />
            </div>

            {/* Field type */}
            <div>
              <label className="block text-xs font-medium text-gray-600 mb-1">
                Field Type
              </label>
              <select
                value={editingField.field_type}
                onChange={(e) => setEditingField({ ...editingField, field_type: e.target.value as SimpleOutputFieldType })}
                className="w-full border border-gray-300 rounded px-2 py-1.5 text-sm focus:ring-purple-500 focus:border-purple-500"
              >
                {FIELD_TYPES.map((t) => (
                  <option key={t.value} value={t.value}>
                    {t.label} ({t.example})
                  </option>
                ))}
              </select>
            </div>
          </div>

          {/* Description */}
          <div>
            <label className="block text-xs font-medium text-gray-600 mb-1">
              Description (for LLM)
            </label>
            <input
              type="text"
              value={editingField.description}
              onChange={(e) => setEditingField({ ...editingField, description: e.target.value })}
              placeholder="e.g., List of Java class imports used in this JSP file"
              className="w-full border border-gray-300 rounded px-2 py-1.5 text-sm focus:ring-purple-500 focus:border-purple-500"
            />
          </div>

          {/* Required checkbox */}
          <div className="flex items-center gap-2">
            <input
              type="checkbox"
              id="field-required"
              checked={editingField.required}
              onChange={(e) => setEditingField({ ...editingField, required: e.target.checked })}
              className="rounded border-gray-300 text-purple-600 focus:ring-purple-500"
            />
            <label htmlFor="field-required" className="text-sm text-gray-600">
              Required field
            </label>
          </div>

          {/* Form actions */}
          <div className="flex items-center gap-2">
            <Button size="sm" onClick={handleSaveField}>
              {editingField.index !== null ? 'Update' : 'Add'} Field
            </Button>
            <Button
              size="sm"
              variant="outline"
              onClick={() => {
                setEditingField(null)
                setError(null)
              }}
            >
              Cancel
            </Button>
          </div>
        </div>
      ) : !showJsonImport ? (
        <div className="flex gap-2">
          <Button variant="outline" onClick={handleAddField} className="flex-1">
            <Plus className="h-4 w-4 mr-1" />
            Add Field
          </Button>
          <Button
            variant="outline"
            onClick={() => setShowJsonImport(true)}
            className="flex-1"
          >
            <FileJson className="h-4 w-4 mr-1" />
            Import from JSON
          </Button>
        </div>
      ) : null}

      {/* Empty state */}
      {fields.length === 0 && !editingField && !showJsonImport && (
        <p className="text-sm text-gray-500 text-center py-2">
          No output fields defined. Add fields manually or import from a JSON sample.
        </p>
      )}
    </div>
  )
}
