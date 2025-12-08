// P7-038: TemplatePreviewPanel - Preview generated prompt
import { useMemo } from 'react'
import type { EnrichmentTemplate, FieldDefinition } from '@/types/enrichment-template'
import { getFieldTypeDisplayName } from '@/types/enrichment-template'

interface TemplatePreviewPanelProps {
  template: Partial<EnrichmentTemplate>
  className?: string
}

// Sample entity context for preview
const SAMPLE_CONTEXT = {
  entity_name: 'UserService',
  entity_type: 'Class',
  qualified_name: 'com.example.services.UserService',
  file_path: 'src/main/java/com/example/services/UserService.java',
  language: 'java',
  source_code: `public class UserService {
    private final UserRepository repository;

    public User findById(String id) {
        return repository.findById(id);
    }

    public User create(CreateUserRequest request) {
        User user = new User(request);
        return repository.save(user);
    }
}`,
  docstring: 'Service for managing user operations',
}

export function TemplatePreviewPanel({ template, className = '' }: TemplatePreviewPanelProps) {
  // Generate preview of rendered prompt
  const renderedPrompt = useMemo(() => {
    if (!template.prompt_template) return ''

    let prompt = template.prompt_template

    // Replace placeholders with sample context
    Object.entries(SAMPLE_CONTEXT).forEach(([key, value]) => {
      const placeholder = `{{${key}}}`
      prompt = prompt.replace(new RegExp(placeholder, 'g'), String(value))
    })

    return prompt
  }, [template.prompt_template])

  // Generate JSON schema preview
  const schemaPreview = useMemo(() => {
    const allFields = [
      ...(template.required_fields || []),
      ...(template.custom_fields || []),
    ]

    const schema: Record<string, unknown> = {}
    allFields.forEach((field) => {
      schema[field.field_name] = getSchemaExample(field)
    })

    return JSON.stringify(schema, null, 2)
  }, [template.required_fields, template.custom_fields])

  return (
    <div className={`space-y-4 ${className}`}>
      {/* System Prompt Preview */}
      {template.system_prompt && (
        <div>
          <h4 className="text-sm font-medium text-gray-700 dark:text-gray-300 mb-2">
            System Prompt
          </h4>
          <div className="bg-gray-50 dark:bg-gray-800 rounded-lg p-4 border border-gray-200 dark:border-gray-700">
            <pre className="text-sm text-gray-700 dark:text-gray-300 whitespace-pre-wrap font-mono">
              {template.system_prompt}
            </pre>
          </div>
        </div>
      )}

      {/* Rendered Prompt Preview */}
      <div>
        <h4 className="text-sm font-medium text-gray-700 dark:text-gray-300 mb-2">
          Rendered Prompt (with sample data)
        </h4>
        <div className="bg-gray-50 dark:bg-gray-800 rounded-lg p-4 border border-gray-200 dark:border-gray-700 max-h-96 overflow-auto">
          <pre className="text-sm text-gray-700 dark:text-gray-300 whitespace-pre-wrap font-mono">
            {renderedPrompt || '(No prompt template defined)'}
          </pre>
        </div>
      </div>

      {/* Expected Output Schema */}
      <div>
        <h4 className="text-sm font-medium text-gray-700 dark:text-gray-300 mb-2">
          Expected Output Schema
        </h4>
        <div className="bg-gray-900 rounded-lg p-4 border border-gray-700 max-h-64 overflow-auto">
          <pre className="text-sm text-green-400 whitespace-pre-wrap font-mono">
            {schemaPreview || '{}'}
          </pre>
        </div>
      </div>

      {/* Field Summary */}
      <div>
        <h4 className="text-sm font-medium text-gray-700 dark:text-gray-300 mb-2">
          Field Summary
        </h4>
        <div className="overflow-x-auto">
          <table className="min-w-full divide-y divide-gray-200 dark:divide-gray-700">
            <thead className="bg-gray-50 dark:bg-gray-800">
              <tr>
                <th className="px-3 py-2 text-left text-xs font-medium text-gray-500 uppercase">
                  Field
                </th>
                <th className="px-3 py-2 text-left text-xs font-medium text-gray-500 uppercase">
                  Type
                </th>
                <th className="px-3 py-2 text-left text-xs font-medium text-gray-500 uppercase">
                  Required
                </th>
                <th className="px-3 py-2 text-left text-xs font-medium text-gray-500 uppercase">
                  Source
                </th>
              </tr>
            </thead>
            <tbody className="divide-y divide-gray-200 dark:divide-gray-700">
              {template.required_fields?.map((field, i) => (
                <tr key={`req-${i}`}>
                  <td className="px-3 py-2 text-sm font-mono">{field.field_name}</td>
                  <td className="px-3 py-2 text-sm text-gray-500">
                    {getFieldTypeDisplayName(field.field_type)}
                  </td>
                  <td className="px-3 py-2">
                    <span className={`px-2 py-0.5 text-xs rounded ${
                      field.is_required
                        ? 'bg-red-100 text-red-700 dark:bg-red-900 dark:text-red-300'
                        : 'bg-gray-100 text-gray-700 dark:bg-gray-800 dark:text-gray-300'
                    }`}>
                      {field.is_required ? 'Yes' : 'No'}
                    </span>
                  </td>
                  <td className="px-3 py-2 text-xs text-blue-600">Standard</td>
                </tr>
              ))}
              {template.custom_fields?.map((field, i) => (
                <tr key={`custom-${i}`}>
                  <td className="px-3 py-2 text-sm font-mono">{field.field_name}</td>
                  <td className="px-3 py-2 text-sm text-gray-500">
                    {getFieldTypeDisplayName(field.field_type)}
                  </td>
                  <td className="px-3 py-2">
                    <span className={`px-2 py-0.5 text-xs rounded ${
                      field.is_required
                        ? 'bg-red-100 text-red-700 dark:bg-red-900 dark:text-red-300'
                        : 'bg-gray-100 text-gray-700 dark:bg-gray-800 dark:text-gray-300'
                    }`}>
                      {field.is_required ? 'Yes' : 'No'}
                    </span>
                  </td>
                  <td className="px-3 py-2 text-xs text-purple-600">Custom</td>
                </tr>
              ))}
            </tbody>
          </table>
        </div>
      </div>
    </div>
  )
}

// Helper to generate example value based on field type
function getSchemaExample(field: FieldDefinition): unknown {
  const { field_type, example } = field

  if (example !== undefined) return example

  if (typeof field_type === 'string') {
    switch (field_type) {
      case 'String':
        return `<${field.field_name}>`
      case 'Integer':
        return 0
      case 'Float':
        return 0.0
      case 'Boolean':
        return true
      default:
        return null
    }
  }

  if ('Enum' in field_type) {
    return field_type.Enum[0] || null
  }

  if ('Array' in field_type) {
    return [`<${field_type.Array}_1>`, `<${field_type.Array}_2>`]
  }

  if ('Object' in field_type) {
    const obj: Record<string, unknown> = {}
    field_type.Object.forEach((f) => {
      obj[f.field_name] = getSchemaExample(f)
    })
    return obj
  }

  return null
}

export default TemplatePreviewPanel
