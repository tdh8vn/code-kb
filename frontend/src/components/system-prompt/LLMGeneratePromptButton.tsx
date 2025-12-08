// P7-034: LLMGeneratePromptButton - Generate system prompt with LLM
import { useState } from 'react'
import { Button } from '@/components/ui/Button'
import { Modal } from '@/components/ui/Modal'
import { systemPromptsApi } from '@/services/api/system-prompts'
import type { GeneratePromptRequest, GeneratedPromptResponse } from '@/types/system-prompt'

interface LLMGeneratePromptButtonProps {
  projectId: string
  onGenerated: (content: string, response: GeneratedPromptResponse) => void
  className?: string
}

export function LLMGeneratePromptButton({
  projectId,
  onGenerated,
  className,
}: LLMGeneratePromptButtonProps) {
  const [showModal, setShowModal] = useState(false)
  const [generating, setGenerating] = useState(false)
  const [error, setError] = useState<string | null>(null)
  const [result, setResult] = useState<GeneratedPromptResponse | null>(null)

  // Options
  const [includeFileStructure, setIncludeFileStructure] = useState(true)
  const [includeDependencies, setIncludeDependencies] = useState(true)
  const [additionalContext, setAdditionalContext] = useState('')
  const [focusAreas, setFocusAreas] = useState('')

  const handleGenerate = async () => {
    setGenerating(true)
    setError(null)
    setResult(null)

    try {
      const request: GeneratePromptRequest = {
        include_file_structure: includeFileStructure,
        include_dependencies: includeDependencies,
        additional_context: additionalContext.trim() || undefined,
        focus_areas: focusAreas
          .split(',')
          .map(a => a.trim())
          .filter(Boolean),
      }

      const response = await systemPromptsApi.generatePrompt(projectId, request)
      setResult(response)
    } catch (e) {
      setError('Failed to generate prompt. Please try again.')
      console.error(e)
    } finally {
      setGenerating(false)
    }
  }

  const handleUseGenerated = () => {
    if (result) {
      onGenerated(result.content, result)
      setShowModal(false)
      setResult(null)
    }
  }

  const handleClose = () => {
    setShowModal(false)
    setResult(null)
    setError(null)
  }

  return (
    <>
      <Button
        variant="outline"
        onClick={() => setShowModal(true)}
        className={className}
      >
        <svg className="w-4 h-4 mr-2" fill="none" viewBox="0 0 24 24" stroke="currentColor">
          <path strokeLinecap="round" strokeLinejoin="round" strokeWidth={2} d="M13 10V3L4 14h7v7l9-11h-7z" />
        </svg>
        Generate with AI
      </Button>

      <Modal
        open={showModal}
        onOpenChange={handleClose}
        title="Generate System Prompt with AI"
      >
        {!result ? (
          <div className="space-y-4">
            <p className="text-gray-600 dark:text-gray-400">
              The AI will analyze your codebase and generate a context-aware system prompt.
            </p>

            {/* Options */}
            <div className="space-y-3">
              <label className="flex items-center gap-2">
                <input
                  type="checkbox"
                  checked={includeFileStructure}
                  onChange={(e) => setIncludeFileStructure(e.target.checked)}
                  className="rounded border-gray-300"
                  disabled={generating}
                />
                <span className="text-sm text-gray-700 dark:text-gray-300">
                  Include file structure analysis
                </span>
              </label>

              <label className="flex items-center gap-2">
                <input
                  type="checkbox"
                  checked={includeDependencies}
                  onChange={(e) => setIncludeDependencies(e.target.checked)}
                  className="rounded border-gray-300"
                  disabled={generating}
                />
                <span className="text-sm text-gray-700 dark:text-gray-300">
                  Include dependency analysis
                </span>
              </label>
            </div>

            {/* Additional Context */}
            <div>
              <label className="block text-sm font-medium text-gray-700 dark:text-gray-300 mb-1">
                Additional Context (optional)
              </label>
              <textarea
                value={additionalContext}
                onChange={(e) => setAdditionalContext(e.target.value)}
                placeholder="Add any specific context about your project..."
                className="w-full px-3 py-2 border border-gray-300 dark:border-gray-600 rounded-md bg-white dark:bg-gray-800 text-gray-900 dark:text-gray-100 min-h-[80px]"
                disabled={generating}
              />
            </div>

            {/* Focus Areas */}
            <div>
              <label className="block text-sm font-medium text-gray-700 dark:text-gray-300 mb-1">
                Focus Areas (comma-separated, optional)
              </label>
              <input
                type="text"
                value={focusAreas}
                onChange={(e) => setFocusAreas(e.target.value)}
                placeholder="e.g., authentication, payment processing, API design"
                className="w-full px-3 py-2 border border-gray-300 dark:border-gray-600 rounded-md bg-white dark:bg-gray-800 text-gray-900 dark:text-gray-100"
                disabled={generating}
              />
            </div>

            {error && (
              <div className="p-3 bg-red-50 dark:bg-red-900/20 border border-red-200 dark:border-red-800 rounded-md">
                <p className="text-sm text-red-700 dark:text-red-300">{error}</p>
              </div>
            )}

            {/* Actions */}
            <div className="flex justify-end gap-2 pt-4 border-t border-gray-200 dark:border-gray-700">
              <Button variant="ghost" onClick={handleClose} disabled={generating}>
                Cancel
              </Button>
              <Button onClick={handleGenerate} loading={generating}>
                {generating ? 'Analyzing Codebase...' : 'Generate Prompt'}
              </Button>
            </div>
          </div>
        ) : (
          <div className="space-y-4">
            {/* Analysis Summary */}
            <div className="p-3 bg-blue-50 dark:bg-blue-900/20 border border-blue-200 dark:border-blue-800 rounded-md">
              <h4 className="text-sm font-medium text-blue-800 dark:text-blue-200 mb-2">
                Analysis Summary
              </h4>
              <div className="grid grid-cols-2 gap-2 text-sm text-blue-700 dark:text-blue-300">
                <div>Files: {result.analysis_summary.total_files}</div>
                <div>Languages: {result.analysis_summary.languages.join(', ') || 'N/A'}</div>
                <div>Frameworks: {result.analysis_summary.frameworks.join(', ') || 'N/A'}</div>
                <div>Patterns: {result.analysis_summary.architecture_patterns.join(', ') || 'N/A'}</div>
              </div>
              <p className="mt-2 text-xs text-blue-600 dark:text-blue-400">
                Model: {result.model_used}
              </p>
            </div>

            {/* Generated Content Preview */}
            <div>
              <label className="block text-sm font-medium text-gray-700 dark:text-gray-300 mb-1">
                Generated Prompt
              </label>
              <div className="max-h-64 overflow-y-auto p-3 bg-gray-50 dark:bg-gray-800 border border-gray-200 dark:border-gray-700 rounded-md">
                <pre className="text-sm text-gray-700 dark:text-gray-300 whitespace-pre-wrap font-mono">
                  {result.content.slice(0, 1000)}
                  {result.content.length > 1000 && '...'}
                </pre>
              </div>
              <p className="mt-1 text-xs text-gray-500">
                {result.content.length} characters
              </p>
            </div>

            {/* Suggestions */}
            {result.suggestions.length > 0 && (
              <div>
                <h4 className="text-sm font-medium text-gray-700 dark:text-gray-300 mb-2">
                  Suggestions
                </h4>
                <ul className="list-disc list-inside text-sm text-gray-600 dark:text-gray-400 space-y-1">
                  {result.suggestions.map((suggestion, i) => (
                    <li key={i}>{suggestion}</li>
                  ))}
                </ul>
              </div>
            )}

            {/* Actions */}
            <div className="flex justify-end gap-2 pt-4 border-t border-gray-200 dark:border-gray-700">
              <Button variant="ghost" onClick={() => setResult(null)}>
                Regenerate
              </Button>
              <Button onClick={handleUseGenerated}>
                Use This Prompt
              </Button>
            </div>
          </div>
        )}
      </Modal>
    </>
  )
}

export default LLMGeneratePromptButton
