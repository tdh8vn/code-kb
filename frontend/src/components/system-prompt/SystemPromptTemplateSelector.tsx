// P7-033: SystemPromptTemplateSelector - Select from templates
import { useState, useEffect } from 'react'
import { Button } from '@/components/ui/Button'
import { Skeleton } from '@/components/ui/Skeleton'
import { systemPromptsApi } from '@/services/api/system-prompts'
import type { SystemPromptTemplateInfo, SystemPromptTemplate } from '@/types/system-prompt'

interface SystemPromptTemplateSelectorProps {
  onSelect: (template: SystemPromptTemplate) => void
  onCancel: () => void
}

export function SystemPromptTemplateSelector({ onSelect, onCancel }: SystemPromptTemplateSelectorProps) {
  const [templates, setTemplates] = useState<SystemPromptTemplateInfo[]>([])
  const [loading, setLoading] = useState(true)
  const [loadingTemplate, setLoadingTemplate] = useState<string | null>(null)
  const [error, setError] = useState<string | null>(null)
  const [selectedCategory, setSelectedCategory] = useState<string | null>(null)

  useEffect(() => {
    loadTemplates()
  }, [])

  const loadTemplates = async () => {
    setLoading(true)
    setError(null)
    try {
      const data = await systemPromptsApi.listTemplates()
      setTemplates(data)
    } catch (e) {
      setError('Failed to load templates')
      console.error(e)
    } finally {
      setLoading(false)
    }
  }

  const handleSelectTemplate = async (templateInfo: SystemPromptTemplateInfo) => {
    setLoadingTemplate(templateInfo.id)
    try {
      const template = await systemPromptsApi.getTemplate(templateInfo.id)
      onSelect(template)
    } catch (e) {
      console.error('Failed to load template:', e)
    } finally {
      setLoadingTemplate(null)
    }
  }

  // Get unique categories
  const categories = Array.from(new Set(templates.map(t => t.category)))
  const filteredTemplates = selectedCategory
    ? templates.filter(t => t.category === selectedCategory)
    : templates

  if (loading) {
    return (
      <div className="space-y-4">
        {[1, 2, 3].map((i) => (
          <Skeleton key={i} className="h-24" />
        ))}
      </div>
    )
  }

  if (error) {
    return (
      <div className="text-center py-8">
        <p className="text-red-500 mb-4">{error}</p>
        <Button variant="outline" onClick={loadTemplates}>
          Retry
        </Button>
      </div>
    )
  }

  return (
    <div className="space-y-4">
      <p className="text-gray-600 dark:text-gray-400">
        Choose a template to start with. You can customize it after selection.
      </p>

      {/* Category Filter */}
      {categories.length > 1 && (
        <div className="flex gap-2 flex-wrap">
          <button
            onClick={() => setSelectedCategory(null)}
            className={`px-3 py-1 text-sm rounded-full transition-colors ${
              selectedCategory === null
                ? 'bg-blue-500 text-white'
                : 'bg-gray-100 dark:bg-gray-700 text-gray-700 dark:text-gray-300 hover:bg-gray-200 dark:hover:bg-gray-600'
            }`}
          >
            All
          </button>
          {categories.map((cat) => (
            <button
              key={cat}
              onClick={() => setSelectedCategory(cat)}
              className={`px-3 py-1 text-sm rounded-full transition-colors ${
                selectedCategory === cat
                  ? 'bg-blue-500 text-white'
                  : 'bg-gray-100 dark:bg-gray-700 text-gray-700 dark:text-gray-300 hover:bg-gray-200 dark:hover:bg-gray-600'
              }`}
            >
              {cat}
            </button>
          ))}
        </div>
      )}

      {/* Template List */}
      <div className="space-y-3 max-h-96 overflow-y-auto">
        {filteredTemplates.map((template) => (
          <div
            key={template.id}
            className="p-4 border border-gray-200 dark:border-gray-700 rounded-lg hover:border-blue-500 cursor-pointer transition-colors"
            onClick={() => handleSelectTemplate(template)}
          >
            <div className="flex items-start justify-between">
              <div className="flex-1">
                <h4 className="font-medium text-gray-900 dark:text-gray-100">
                  {template.name}
                </h4>
                <p className="mt-1 text-sm text-gray-600 dark:text-gray-400">
                  {template.description}
                </p>
                {template.variables.length > 0 && (
                  <div className="mt-2 flex flex-wrap gap-1">
                    {template.variables.map((v) => (
                      <span
                        key={v}
                        className="px-2 py-0.5 text-xs bg-blue-100 dark:bg-blue-900 text-blue-700 dark:text-blue-300 rounded font-mono"
                      >
                        {`{{${v}}}`}
                      </span>
                    ))}
                  </div>
                )}
              </div>
              <div className="ml-4">
                {loadingTemplate === template.id ? (
                  <div className="w-6 h-6 border-2 border-blue-500 border-t-transparent rounded-full animate-spin" />
                ) : (
                  <span className="px-2 py-1 text-xs bg-gray-100 dark:bg-gray-700 text-gray-600 dark:text-gray-400 rounded">
                    {template.category}
                  </span>
                )}
              </div>
            </div>
          </div>
        ))}
      </div>

      {filteredTemplates.length === 0 && (
        <div className="text-center py-8 text-gray-500 dark:text-gray-400">
          No templates available
        </div>
      )}

      {/* Actions */}
      <div className="flex justify-end pt-4 border-t border-gray-200 dark:border-gray-700">
        <Button variant="ghost" onClick={onCancel}>
          Cancel
        </Button>
      </div>
    </div>
  )
}

export default SystemPromptTemplateSelector
