// P7-032: SystemPromptEditor - Markdown editor with preview
import { useState, useEffect } from 'react'
import { Button } from '@/components/ui/Button'
import { systemPromptsApi } from '@/services/api/system-prompts'
import type {
  SystemPrompt,
  SystemPromptTemplate,
  GeneratedPromptResponse,
  StalenessReport,
} from '@/types/system-prompt'
import { getCreationMethodDisplayName, getStalenessColor } from '@/types/system-prompt'
import { SystemPromptTemplateSelector } from './SystemPromptTemplateSelector'
import { LLMGeneratePromptButton } from './LLMGeneratePromptButton'

interface SystemPromptEditorProps {
  projectId: string
  prompt?: SystemPrompt | null
  onSave: (content: string, method: 'Template' | 'LLMGenerated' | 'Manual' | 'Hybrid', templateId?: string) => Promise<void>
  onCancel?: () => void
  isLoading?: boolean
  showSaveButton?: boolean
}

type EditorMode = 'edit' | 'preview' | 'split'

export function SystemPromptEditor({
  projectId,
  prompt,
  onSave,
  onCancel,
  isLoading,
  showSaveButton = true,
}: SystemPromptEditorProps) {
  const [content, setContent] = useState(prompt?.content || '')
  const [mode, setMode] = useState<EditorMode>('split')
  const [showTemplateSelector, setShowTemplateSelector] = useState(false)
  const [staleness, setStaleness] = useState<StalenessReport | null>(null)
  const [checkingStaleness, setCheckingStaleness] = useState(false)
  const [saving, setSaving] = useState(false)
  const [selectedTemplateId, setSelectedTemplateId] = useState<string | undefined>(prompt?.template_id)
  const [creationMethod, setCreationMethod] = useState<'Manual' | 'Template' | 'LLMGenerated' | 'Hybrid'>(
    (prompt?.creation_method as 'Manual' | 'Template' | 'LLMGenerated' | 'Hybrid') || 'Manual'
  )

  useEffect(() => {
    if (prompt) {
      setContent(prompt.content)
      setSelectedTemplateId(prompt.template_id)
      setCreationMethod((prompt.creation_method as 'Manual' | 'Template' | 'LLMGenerated' | 'Hybrid') || 'Manual')
    }
  }, [prompt])

  useEffect(() => {
    if (prompt?.is_stale) {
      checkStaleness()
    }
  }, [prompt?.is_stale])

  const checkStaleness = async () => {
    setCheckingStaleness(true)
    try {
      const report = await systemPromptsApi.checkStaleness(projectId)
      setStaleness(report)
    } catch (e) {
      console.error('Failed to check staleness:', e)
    } finally {
      setCheckingStaleness(false)
    }
  }

  const handleTemplateSelect = (template: SystemPromptTemplate) => {
    setContent(template.template_content)
    setSelectedTemplateId(template.id)
    setCreationMethod('Template')
    setShowTemplateSelector(false)
  }

  const handleLLMGenerated = (generatedContent: string, _response: GeneratedPromptResponse) => {
    setContent(generatedContent)
    setSelectedTemplateId(undefined)
    setCreationMethod('LLMGenerated')
  }

  const handleSave = async () => {
    if (!content.trim()) return
    setSaving(true)
    try {
      await onSave(content, creationMethod, selectedTemplateId)
    } finally {
      setSaving(false)
    }
  }

  // Simple markdown preview (basic)
  const renderPreview = (text: string) => {
    return text
      .split('\n')
      .map((line, i) => {
        // Headers
        if (line.startsWith('# ')) {
          return <h1 key={i} className="text-2xl font-bold mb-2">{line.slice(2)}</h1>
        }
        if (line.startsWith('## ')) {
          return <h2 key={i} className="text-xl font-bold mb-2">{line.slice(3)}</h2>
        }
        if (line.startsWith('### ')) {
          return <h3 key={i} className="text-lg font-bold mb-2">{line.slice(4)}</h3>
        }
        // Lists
        if (line.startsWith('- ')) {
          return <li key={i} className="ml-4">{line.slice(2)}</li>
        }
        if (line.match(/^\d+\. /)) {
          return <li key={i} className="ml-4 list-decimal">{line.replace(/^\d+\. /, '')}</li>
        }
        // Code blocks
        if (line.startsWith('```')) {
          return null // Skip code block markers
        }
        // Empty lines
        if (!line.trim()) {
          return <br key={i} />
        }
        // Regular text
        return <p key={i} className="mb-2">{line}</p>
      })
  }

  return (
    <div className="space-y-4">
      {/* Staleness Warning */}
      {prompt?.is_stale && staleness && (
        <div className={`p-3 rounded-md border ${getStalenessColor(staleness.staleness.staleness_level)}`}>
          <div className="flex items-start justify-between">
            <div>
              <h4 className="font-medium">System prompt may be out of date</h4>
              <p className="text-sm mt-1">{staleness.staleness.reason}</p>
              {staleness.staleness.recommendation && (
                <p className="text-sm mt-1 font-medium">
                  Recommendation: {staleness.staleness.recommendation}
                </p>
              )}
            </div>
            <Button
              variant="outline"
              size="sm"
              onClick={checkStaleness}
              loading={checkingStaleness}
            >
              Recheck
            </Button>
          </div>
          {staleness.changes_since_prompt && (
            <div className="mt-2 text-sm">
              <span className="mr-4">+{staleness.changes_since_prompt.files_added} files</span>
              <span className="mr-4">~{staleness.changes_since_prompt.files_modified} modified</span>
              <span>-{staleness.changes_since_prompt.files_deleted} deleted</span>
            </div>
          )}
        </div>
      )}

      {/* Toolbar */}
      <div className="flex items-center justify-between">
        <div className="flex items-center gap-2">
          <Button
            variant="outline"
            size="sm"
            onClick={() => setShowTemplateSelector(true)}
          >
            <svg className="w-4 h-4 mr-1" fill="none" viewBox="0 0 24 24" stroke="currentColor">
              <path strokeLinecap="round" strokeLinejoin="round" strokeWidth={2} d="M9 12h6m-6 4h6m2 5H7a2 2 0 01-2-2V5a2 2 0 012-2h5.586a1 1 0 01.707.293l5.414 5.414a1 1 0 01.293.707V19a2 2 0 01-2 2z" />
            </svg>
            Use Template
          </Button>
          <LLMGeneratePromptButton
            projectId={projectId}
            onGenerated={handleLLMGenerated}
          />
        </div>

        {/* View Mode Toggle */}
        <div className="flex rounded-lg border border-gray-200 dark:border-gray-700 overflow-hidden">
          {(['edit', 'split', 'preview'] as EditorMode[]).map((m) => (
            <button
              key={m}
              onClick={() => setMode(m)}
              className={`px-3 py-1 text-sm font-medium transition-colors ${
                mode === m
                  ? 'bg-blue-500 text-white'
                  : 'bg-white dark:bg-gray-800 text-gray-700 dark:text-gray-300 hover:bg-gray-50 dark:hover:bg-gray-700'
              }`}
            >
              {m.charAt(0).toUpperCase() + m.slice(1)}
            </button>
          ))}
        </div>
      </div>

      {/* Editor Area */}
      <div className={`grid gap-4 ${mode === 'split' ? 'grid-cols-2' : 'grid-cols-1'}`}>
        {/* Edit Panel */}
        {(mode === 'edit' || mode === 'split') && (
          <div className="space-y-2">
            <label className="block text-sm font-medium text-gray-700 dark:text-gray-300">
              Content (Markdown)
            </label>
            <textarea
              value={content}
              onChange={(e) => {
                setContent(e.target.value)
                if (creationMethod !== 'Manual' && creationMethod !== 'Hybrid') {
                  setCreationMethod('Hybrid')
                }
              }}
              className="w-full px-3 py-2 border border-gray-300 dark:border-gray-600 rounded-md bg-white dark:bg-gray-800 text-gray-900 dark:text-gray-100 font-mono text-sm"
              style={{ minHeight: '400px' }}
              disabled={isLoading || saving}
              placeholder="Enter your system prompt in Markdown format..."
            />
          </div>
        )}

        {/* Preview Panel */}
        {(mode === 'preview' || mode === 'split') && (
          <div className="space-y-2">
            <label className="block text-sm font-medium text-gray-700 dark:text-gray-300">
              Preview
            </label>
            <div
              className="w-full px-4 py-3 border border-gray-300 dark:border-gray-600 rounded-md bg-gray-50 dark:bg-gray-800/50 text-gray-900 dark:text-gray-100 overflow-y-auto prose prose-sm dark:prose-invert max-w-none"
              style={{ minHeight: '400px' }}
            >
              {content ? renderPreview(content) : (
                <p className="text-gray-400 italic">Preview will appear here...</p>
              )}
            </div>
          </div>
        )}
      </div>

      {/* Metadata */}
      {prompt && (
        <div className="text-sm text-gray-500 dark:text-gray-400 flex items-center gap-4">
          <span>Version: {prompt.version}</span>
          <span>Method: {getCreationMethodDisplayName(prompt.creation_method)}</span>
          {prompt.last_edited_by && <span>Last edited by: {prompt.last_edited_by}</span>}
        </div>
      )}

      {/* Actions */}
      {showSaveButton && (
        <div className="flex justify-end gap-2 pt-4 border-t border-gray-200 dark:border-gray-700">
          {onCancel && (
            <Button variant="ghost" onClick={onCancel} disabled={isLoading || saving}>
              Cancel
            </Button>
          )}
          <Button
            onClick={handleSave}
            loading={isLoading || saving}
            disabled={!content.trim()}
          >
            {prompt ? 'Save Changes' : 'Create System Prompt'}
          </Button>
        </div>
      )}

      {/* Template Selector Modal */}
      {showTemplateSelector && (
        <div className="fixed inset-0 bg-black/50 flex items-center justify-center z-50">
          <div className="bg-white dark:bg-gray-800 rounded-lg shadow-xl max-w-2xl w-full mx-4 p-6 max-h-[90vh] overflow-y-auto">
            <h3 className="text-lg font-medium text-gray-900 dark:text-gray-100 mb-4">
              Select Template
            </h3>
            <SystemPromptTemplateSelector
              onSelect={handleTemplateSelect}
              onCancel={() => setShowTemplateSelector(false)}
            />
          </div>
        </div>
      )}
    </div>
  )
}

export default SystemPromptEditor
