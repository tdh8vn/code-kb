// P9-029: OutputFieldsBuilder - Builder for output field definitions
import { useState } from 'react'
import { Plus, Trash2, GripVertical, AlertCircle } from 'lucide-react'
import { Button } from '@/components/ui/Button'
import type { OutputFieldDef, OutputFieldType } from '@/types/dynamic-node-type'

interface OutputFieldsBuilderProps {
  fields: OutputFieldDef[]
  onChange: (fields: OutputFieldDef[]) => void
}

const FIELD_TYPES: { value: OutputFieldType; label: string; example: string }[] = [
  { value: 'string', label: 'String', example: '"text value"' },
  { value: 'integer', label: 'Integer', example: '42' },
  { value: 'boolean', label: 'Boolean', example: 'true/false' },
  { value: 'string_array', label: 'String Array', example: '["a", "b"]' },
  { value: 'object', label: 'Object', example: '{ ... }' },
]

interface EditingField {
  index: number | null // null = new field
  name: string
  field_type: OutputFieldType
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
      field_type: field.field_type,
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
                    {field.field_type}
                  </span>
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
                onChange={(e) => setEditingField({ ...editingField, field_type: e.target.value as OutputFieldType })}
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
      ) : (
        <Button variant="outline" onClick={handleAddField} className="w-full">
          <Plus className="h-4 w-4 mr-1" />
          Add Output Field
        </Button>
      )}

      {/* Empty state */}
      {fields.length === 0 && !editingField && (
        <p className="text-sm text-gray-500 text-center py-2">
          No output fields defined. Add fields to specify what data the LLM should extract.
        </p>
      )}
    </div>
  )
}
