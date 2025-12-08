// P7-037: FieldDefinitionBuilder - Visual builder for field schema
import { useState } from 'react'
import { Button } from '@/components/ui/Button'
import { Input } from '@/components/ui/Input'
import type { FieldDefinition, FieldType } from '@/types/enrichment-template'
import { getFieldTypeDisplayName } from '@/types/enrichment-template'

interface FieldDefinitionBuilderProps {
  fields: FieldDefinition[]
  onChange: (fields: FieldDefinition[]) => void
  readonly?: boolean
}

const SIMPLE_TYPES = ['String', 'Integer', 'Float', 'Boolean']

export function FieldDefinitionBuilder({
  fields,
  onChange,
  readonly = false,
}: FieldDefinitionBuilderProps) {
  const [newField, setNewField] = useState<Partial<FieldDefinition>>({
    field_name: '',
    field_type: 'String',
    description: '',
    is_required: true,
  })
  const [showAddForm, setShowAddForm] = useState(false)
  const [enumValues, setEnumValues] = useState<string>('')

  const handleAddField = () => {
    if (!newField.field_name || !newField.description) return

    let fieldType: FieldType = newField.field_type as FieldType

    // Handle enum type
    if (enumValues.trim()) {
      fieldType = { Enum: enumValues.split(',').map(v => v.trim()).filter(Boolean) }
    }

    const field: FieldDefinition = {
      field_name: newField.field_name,
      field_type: fieldType,
      description: newField.description,
      is_required: newField.is_required ?? true,
      default_value: newField.default_value,
      example: newField.example,
    }

    onChange([...fields, field])
    setNewField({
      field_name: '',
      field_type: 'String',
      description: '',
      is_required: true,
    })
    setEnumValues('')
    setShowAddForm(false)
  }

  const handleRemoveField = (index: number) => {
    const updated = fields.filter((_, i) => i !== index)
    onChange(updated)
  }

  const handleMoveField = (index: number, direction: 'up' | 'down') => {
    const newIndex = direction === 'up' ? index - 1 : index + 1
    if (newIndex < 0 || newIndex >= fields.length) return

    const updated = [...fields]
    const [removed] = updated.splice(index, 1)
    updated.splice(newIndex, 0, removed)
    onChange(updated)
  }

  const handleToggleRequired = (index: number) => {
    const updated = fields.map((field, i) =>
      i === index ? { ...field, is_required: !field.is_required } : field
    )
    onChange(updated)
  }

  return (
    <div className="space-y-4">
      {/* Field List */}
      <div className="space-y-2">
        {fields.map((field, index) => (
          <div
            key={index}
            className="flex items-start gap-3 p-3 bg-gray-50 dark:bg-gray-800 rounded-lg border border-gray-200 dark:border-gray-700"
          >
            {/* Field Info */}
            <div className="flex-1 min-w-0">
              <div className="flex items-center gap-2">
                <span className="font-mono text-sm font-medium text-gray-900 dark:text-gray-100">
                  {field.field_name}
                </span>
                {field.is_required && (
                  <span className="px-1.5 py-0.5 text-xs bg-red-100 text-red-700 dark:bg-red-900 dark:text-red-300 rounded">
                    Required
                  </span>
                )}
                <span className="px-1.5 py-0.5 text-xs bg-blue-100 text-blue-700 dark:bg-blue-900 dark:text-blue-300 rounded">
                  {getFieldTypeDisplayName(field.field_type)}
                </span>
              </div>
              <p className="mt-1 text-sm text-gray-600 dark:text-gray-400 truncate">
                {field.description}
              </p>
              {field.example !== undefined && (
                <p className="mt-1 text-xs text-gray-500">
                  Example: <code className="bg-gray-200 dark:bg-gray-700 px-1 rounded">{String(JSON.stringify(field.example))}</code>
                </p>
              )}
            </div>

            {/* Actions */}
            {!readonly && (
              <div className="flex items-center gap-1">
                <button
                  onClick={() => handleMoveField(index, 'up')}
                  disabled={index === 0}
                  className="p-1 text-gray-400 hover:text-gray-600 disabled:opacity-30"
                  title="Move up"
                >
                  <svg className="w-4 h-4" fill="none" viewBox="0 0 24 24" stroke="currentColor">
                    <path strokeLinecap="round" strokeLinejoin="round" strokeWidth={2} d="M5 15l7-7 7 7" />
                  </svg>
                </button>
                <button
                  onClick={() => handleMoveField(index, 'down')}
                  disabled={index === fields.length - 1}
                  className="p-1 text-gray-400 hover:text-gray-600 disabled:opacity-30"
                  title="Move down"
                >
                  <svg className="w-4 h-4" fill="none" viewBox="0 0 24 24" stroke="currentColor">
                    <path strokeLinecap="round" strokeLinejoin="round" strokeWidth={2} d="M19 9l-7 7-7-7" />
                  </svg>
                </button>
                <button
                  onClick={() => handleToggleRequired(index)}
                  className="p-1 text-gray-400 hover:text-gray-600"
                  title={field.is_required ? 'Make optional' : 'Make required'}
                >
                  <svg className="w-4 h-4" fill="none" viewBox="0 0 24 24" stroke="currentColor">
                    <path strokeLinecap="round" strokeLinejoin="round" strokeWidth={2} d="M11.049 2.927c.3-.921 1.603-.921 1.902 0l1.519 4.674a1 1 0 00.95.69h4.915c.969 0 1.371 1.24.588 1.81l-3.976 2.888a1 1 0 00-.363 1.118l1.518 4.674c.3.922-.755 1.688-1.538 1.118l-3.976-2.888a1 1 0 00-1.176 0l-3.976 2.888c-.783.57-1.838-.197-1.538-1.118l1.518-4.674a1 1 0 00-.363-1.118l-3.976-2.888c-.784-.57-.38-1.81.588-1.81h4.914a1 1 0 00.951-.69l1.519-4.674z" />
                  </svg>
                </button>
                <button
                  onClick={() => handleRemoveField(index)}
                  className="p-1 text-red-400 hover:text-red-600"
                  title="Remove field"
                >
                  <svg className="w-4 h-4" fill="none" viewBox="0 0 24 24" stroke="currentColor">
                    <path strokeLinecap="round" strokeLinejoin="round" strokeWidth={2} d="M19 7l-.867 12.142A2 2 0 0116.138 21H7.862a2 2 0 01-1.995-1.858L5 7m5 4v6m4-6v6m1-10V4a1 1 0 00-1-1h-4a1 1 0 00-1 1v3M4 7h16" />
                  </svg>
                </button>
              </div>
            )}
          </div>
        ))}

        {fields.length === 0 && (
          <div className="text-center py-8 text-gray-500 dark:text-gray-400">
            No fields defined. Add fields to define what the LLM should extract.
          </div>
        )}
      </div>

      {/* Add Field Form */}
      {!readonly && (
        <>
          {showAddForm ? (
            <div className="p-4 border-2 border-dashed border-gray-300 dark:border-gray-600 rounded-lg space-y-4">
              <div className="grid grid-cols-2 gap-4">
                <div>
                  <label className="block text-sm font-medium text-gray-700 dark:text-gray-300 mb-1">
                    Field Name *
                  </label>
                  <Input
                    value={newField.field_name || ''}
                    onChange={(e) => setNewField({ ...newField, field_name: e.target.value })}
                    placeholder="e.g., business_purpose"
                    className="font-mono"
                  />
                </div>
                <div>
                  <label className="block text-sm font-medium text-gray-700 dark:text-gray-300 mb-1">
                    Field Type *
                  </label>
                  <select
                    value={typeof newField.field_type === 'string' ? newField.field_type : 'Enum'}
                    onChange={(e) => {
                      if (e.target.value === 'Enum') {
                        setNewField({ ...newField, field_type: 'String' })
                      } else {
                        setNewField({ ...newField, field_type: e.target.value })
                        setEnumValues('')
                      }
                    }}
                    className="w-full px-3 py-2 border border-gray-300 dark:border-gray-600 rounded-md bg-white dark:bg-gray-800"
                  >
                    {SIMPLE_TYPES.map((type) => (
                      <option key={type} value={type}>
                        {type}
                      </option>
                    ))}
                    <option value="Enum">Enum (list of values)</option>
                    <option value="Array">Array</option>
                  </select>
                </div>
              </div>

              {/* Enum values input */}
              {typeof newField.field_type !== 'string' || enumValues ? null : (
                <div>
                  <label className="block text-sm font-medium text-gray-700 dark:text-gray-300 mb-1">
                    Enum Values (comma-separated)
                  </label>
                  <Input
                    value={enumValues}
                    onChange={(e) => setEnumValues(e.target.value)}
                    placeholder="e.g., Low, Medium, High"
                  />
                </div>
              )}

              <div>
                <label className="block text-sm font-medium text-gray-700 dark:text-gray-300 mb-1">
                  Description *
                </label>
                <Input
                  value={newField.description || ''}
                  onChange={(e) => setNewField({ ...newField, description: e.target.value })}
                  placeholder="Describe what this field should contain"
                />
              </div>

              <div className="flex items-center gap-4">
                <label className="flex items-center gap-2">
                  <input
                    type="checkbox"
                    checked={newField.is_required ?? true}
                    onChange={(e) => setNewField({ ...newField, is_required: e.target.checked })}
                    className="rounded border-gray-300"
                  />
                  <span className="text-sm text-gray-700 dark:text-gray-300">Required field</span>
                </label>
              </div>

              <div className="flex justify-end gap-2">
                <Button variant="ghost" onClick={() => setShowAddForm(false)}>
                  Cancel
                </Button>
                <Button
                  onClick={handleAddField}
                  disabled={!newField.field_name || !newField.description}
                >
                  Add Field
                </Button>
              </div>
            </div>
          ) : (
            <Button
              variant="outline"
              className="w-full"
              onClick={() => setShowAddForm(true)}
            >
              <svg className="w-4 h-4 mr-2" fill="none" viewBox="0 0 24 24" stroke="currentColor">
                <path strokeLinecap="round" strokeLinejoin="round" strokeWidth={2} d="M12 4v16m8-8H4" />
              </svg>
              Add Field
            </Button>
          )}
        </>
      )}
    </div>
  )
}

export default FieldDefinitionBuilder
