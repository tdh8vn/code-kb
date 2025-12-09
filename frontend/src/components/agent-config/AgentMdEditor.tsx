// P9-014: AgentMdEditor - Markdown editor for Agent.md configuration
import { useState, useCallback, useEffect } from 'react'
import { Save, Eye, EyeOff, RefreshCw, FileText } from 'lucide-react'
import { Button } from '@/components/ui/Button'
import type { AgentConfig } from '@/types/agent-config'

interface AgentMdEditorProps {
  config: AgentConfig | null
  onSave: (content: string) => Promise<void>
  isLoading?: boolean
}

const DEFAULT_TEMPLATE = `# Project Agent Configuration

## Overview
Describe your project's purpose, architecture, and key components here.

## Tech Stack
- Language:
- Framework:
- Database:

## Business Domains
List the main business domains/features:
1.
2.
3.

## Coding Conventions
-
-

## Important Notes
-
`

export function AgentMdEditor({ config, onSave, isLoading = false }: AgentMdEditorProps) {
  const [content, setContent] = useState('')
  const [showPreview, setShowPreview] = useState(false)
  const [isSaving, setIsSaving] = useState(false)
  const [hasChanges, setHasChanges] = useState(false)

  // Initialize content from config
  useEffect(() => {
    if (config?.agent_md_content) {
      setContent(config.agent_md_content)
      setHasChanges(false)
    } else if (!config) {
      setContent(DEFAULT_TEMPLATE)
      setHasChanges(false)
    }
  }, [config])

  // Track changes
  const handleContentChange = useCallback((newContent: string) => {
    setContent(newContent)
    setHasChanges(newContent !== (config?.agent_md_content || DEFAULT_TEMPLATE))
  }, [config])

  // Save handler
  const handleSave = useCallback(async () => {
    if (!hasChanges) return

    setIsSaving(true)
    try {
      await onSave(content)
      setHasChanges(false)
    } finally {
      setIsSaving(false)
    }
  }, [content, hasChanges, onSave])

  // Reset to default template
  const handleReset = useCallback(() => {
    handleContentChange(DEFAULT_TEMPLATE)
  }, [handleContentChange])

  // Simple markdown to HTML renderer
  const renderMarkdown = useCallback((md: string) => {
    return md
      .split('\n')
      .map((line) => {
        // Headers
        if (line.startsWith('### ')) {
          return `<h3 class="text-lg font-semibold mt-4 mb-2">${line.slice(4)}</h3>`
        }
        if (line.startsWith('## ')) {
          return `<h2 class="text-xl font-semibold mt-6 mb-2 text-blue-600">${line.slice(3)}</h2>`
        }
        if (line.startsWith('# ')) {
          return `<h1 class="text-2xl font-bold mb-4">${line.slice(2)}</h1>`
        }
        // List items
        if (line.startsWith('- ')) {
          return `<li class="ml-4 list-disc">${line.slice(2)}</li>`
        }
        if (/^\d+\.\s/.test(line)) {
          return `<li class="ml-4 list-decimal">${line.replace(/^\d+\.\s/, '')}</li>`
        }
        // Empty line = paragraph break
        if (line.trim() === '') {
          return '<br />'
        }
        // Regular text
        return `<p class="mb-1">${line}</p>`
      })
      .join('')
  }, [])

  return (
    <div className="space-y-4">
      {/* Header */}
      <div className="flex items-center justify-between">
        <div className="flex items-center gap-2">
          <FileText className="h-5 w-5 text-blue-600" />
          <h3 className="text-lg font-medium text-gray-900">Agent.md Configuration</h3>
        </div>
        <div className="flex items-center gap-2">
          <Button
            variant="outline"
            size="sm"
            onClick={() => setShowPreview(!showPreview)}
          >
            {showPreview ? (
              <>
                <EyeOff className="h-4 w-4 mr-1" />
                Hide Preview
              </>
            ) : (
              <>
                <Eye className="h-4 w-4 mr-1" />
                Show Preview
              </>
            )}
          </Button>
          <Button
            variant="outline"
            size="sm"
            onClick={handleReset}
          >
            <RefreshCw className="h-4 w-4 mr-1" />
            Reset
          </Button>
          <Button
            onClick={handleSave}
            disabled={!hasChanges || isSaving || isLoading}
            loading={isSaving}
          >
            <Save className="h-4 w-4 mr-1" />
            Save
          </Button>
        </div>
      </div>

      {/* Description */}
      <p className="text-sm text-gray-500">
        Configure your project's Agent.md file. This markdown content will be used as context
        for AI agents when analyzing your codebase.
      </p>

      {/* Editor and Preview */}
      <div className={`grid ${showPreview ? 'grid-cols-2 gap-4' : 'grid-cols-1'}`}>
        {/* Editor */}
        <div className="space-y-2">
          <label className="text-sm font-medium text-gray-700">Markdown Content</label>
          <textarea
            value={content}
            onChange={(e) => handleContentChange(e.target.value)}
            disabled={isLoading}
            placeholder="Write your Agent.md content here..."
            className="w-full h-96 font-mono text-sm border border-gray-300 rounded-lg p-3 focus:ring-2 focus:ring-blue-500 focus:border-blue-500 disabled:bg-gray-100"
          />
          <div className="flex items-center justify-between text-xs text-gray-500">
            <span>
              {content.split('\n').length} lines, {content.length} characters
            </span>
            {hasChanges && (
              <span className="text-orange-600 font-medium">Unsaved changes</span>
            )}
          </div>
        </div>

        {/* Preview */}
        {showPreview && (
          <div className="space-y-2">
            <label className="text-sm font-medium text-gray-700">Preview</label>
            <div
              className="h-96 border border-gray-300 rounded-lg p-4 overflow-y-auto bg-white prose prose-sm max-w-none"
              dangerouslySetInnerHTML={{ __html: renderMarkdown(content) }}
            />
          </div>
        )}
      </div>

      {/* Help text */}
      <div className="bg-gray-50 border border-gray-200 rounded-lg p-3 text-sm text-gray-600">
        <strong>Tips:</strong>
        <ul className="mt-1 space-y-1 list-disc list-inside">
          <li>Use <code className="bg-gray-100 px-1 rounded"># Heading</code> for main sections</li>
          <li>Use <code className="bg-gray-100 px-1 rounded">## Subheading</code> for subsections</li>
          <li>Use <code className="bg-gray-100 px-1 rounded">- item</code> for bullet points</li>
          <li>Describe your project's architecture, tech stack, and coding conventions</li>
        </ul>
      </div>
    </div>
  )
}
