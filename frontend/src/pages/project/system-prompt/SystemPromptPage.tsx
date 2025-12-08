// P7-032: SystemPromptPage - System prompt management
import { useState, useEffect } from 'react'
import { useParams } from 'react-router-dom'
import { Button } from '@/components/ui/Button'
import { Skeleton } from '@/components/ui/Skeleton'
import { Modal } from '@/components/ui/Modal'
import { SystemPromptEditor } from '@/components/system-prompt'
import { systemPromptsApi } from '@/services/api/system-prompts'
import type { SystemPrompt, SystemPromptVersionInfo } from '@/types/system-prompt'
import { getCreationMethodDisplayName } from '@/types/system-prompt'

export function SystemPromptPage() {
  const { id: projectId } = useParams<{ id: string }>()

  const [prompt, setPrompt] = useState<SystemPrompt | null>(null)
  const [versions, setVersions] = useState<SystemPromptVersionInfo[]>([])
  const [loading, setLoading] = useState(true)
  const [error, setError] = useState<string | null>(null)
  const [showVersionsModal, setShowVersionsModal] = useState(false)
  const [saving, setSaving] = useState(false)

  useEffect(() => {
    loadPrompt()
  }, [projectId])

  const loadPrompt = async () => {
    if (!projectId) return
    setLoading(true)
    setError(null)
    try {
      const data = await systemPromptsApi.getActive(projectId)
      setPrompt(data)
    } catch (e) {
      setError('Failed to load system prompt')
      console.error(e)
    } finally {
      setLoading(false)
    }
  }

  const loadVersions = async () => {
    if (!projectId) return
    try {
      const data = await systemPromptsApi.listVersions(projectId)
      setVersions(data)
    } catch (e) {
      console.error('Failed to load versions:', e)
    }
  }

  const handleSave = async (
    content: string,
    method: 'Template' | 'LLMGenerated' | 'Manual' | 'Hybrid',
    templateId?: string
  ) => {
    if (!projectId) return
    setSaving(true)
    try {
      if (prompt) {
        // Update existing
        await systemPromptsApi.update(projectId, prompt.id, { content })
      } else {
        // Create new
        await systemPromptsApi.create(projectId, {
          content,
          creation_method: method,
          template_id: templateId,
        })
      }
      await loadPrompt()
    } catch (e) {
      console.error('Failed to save prompt:', e)
    } finally {
      setSaving(false)
    }
  }

  const handleActivateVersion = async (versionId: string) => {
    if (!projectId) return
    try {
      await systemPromptsApi.activateVersion(projectId, versionId)
      setShowVersionsModal(false)
      await loadPrompt()
    } catch (e) {
      console.error('Failed to activate version:', e)
    }
  }

  const handleDelete = async () => {
    if (!projectId || !prompt) return
    if (!confirm('Delete this system prompt? This will remove all versions.')) return
    try {
      await systemPromptsApi.delete(projectId, prompt.id)
      setPrompt(null)
    } catch (e) {
      console.error('Failed to delete prompt:', e)
    }
  }

  const openVersionsModal = () => {
    loadVersions()
    setShowVersionsModal(true)
  }

  if (loading) {
    return (
      <div className="p-6 max-w-4xl mx-auto space-y-6">
        <Skeleton className="h-10 w-64" />
        <Skeleton className="h-96" />
      </div>
    )
  }

  return (
    <div className="p-6 max-w-4xl mx-auto">
      {/* Header */}
      <div className="flex items-center justify-between mb-6">
        <div>
          <h1 className="text-2xl font-bold text-gray-900 dark:text-gray-100">
            System Prompt
          </h1>
          <p className="text-gray-600 dark:text-gray-400 mt-1">
            Configure the context provided to AI during code analysis
          </p>
        </div>
        <div className="flex gap-2">
          {prompt && (
            <>
              <Button variant="outline" onClick={openVersionsModal}>
                <svg className="w-4 h-4 mr-2" fill="none" viewBox="0 0 24 24" stroke="currentColor">
                  <path strokeLinecap="round" strokeLinejoin="round" strokeWidth={2} d="M12 8v4l3 3m6-3a9 9 0 11-18 0 9 9 0 0118 0z" />
                </svg>
                History
              </Button>
              <Button
                variant="ghost"
                onClick={handleDelete}
                className="text-red-500 hover:text-red-700"
              >
                Delete
              </Button>
            </>
          )}
        </div>
      </div>

      {/* Error */}
      {error && (
        <div className="p-4 bg-red-50 dark:bg-red-900/20 border border-red-200 dark:border-red-800 rounded-md mb-6">
          <p className="text-red-700 dark:text-red-300">{error}</p>
          <Button variant="outline" className="mt-2" onClick={loadPrompt}>
            Retry
          </Button>
        </div>
      )}

      {/* No prompt yet */}
      {!prompt && !loading && !error && (
        <div className="bg-white dark:bg-gray-800 border border-gray-200 dark:border-gray-700 rounded-lg p-8 text-center mb-6">
          <div className="w-16 h-16 bg-blue-100 dark:bg-blue-900 rounded-full flex items-center justify-center mx-auto mb-4">
            <svg className="w-8 h-8 text-blue-600 dark:text-blue-400" fill="none" viewBox="0 0 24 24" stroke="currentColor">
              <path strokeLinecap="round" strokeLinejoin="round" strokeWidth={2} d="M9 12h6m-6 4h6m2 5H7a2 2 0 01-2-2V5a2 2 0 012-2h5.586a1 1 0 01.707.293l5.414 5.414a1 1 0 01.293.707V19a2 2 0 01-2 2z" />
            </svg>
          </div>
          <h3 className="text-lg font-medium text-gray-900 dark:text-gray-100 mb-2">
            No System Prompt Configured
          </h3>
          <p className="text-gray-600 dark:text-gray-400 mb-4">
            Create a system prompt to provide context to AI during code analysis.
            You can start from a template, generate one with AI, or write your own.
          </p>
        </div>
      )}

      {/* Editor */}
      {projectId && (
        <div className="bg-white dark:bg-gray-800 border border-gray-200 dark:border-gray-700 rounded-lg p-6">
          <SystemPromptEditor
            projectId={projectId}
            prompt={prompt}
            onSave={handleSave}
            isLoading={saving}
          />
        </div>
      )}

      {/* Version History Modal */}
      <Modal
        open={showVersionsModal}
        onOpenChange={setShowVersionsModal}
        title="Version History"
      >
        <div className="space-y-4">
          {versions.length === 0 ? (
            <p className="text-center text-gray-500 dark:text-gray-400 py-8">
              No version history available
            </p>
          ) : (
            <div className="space-y-2 max-h-96 overflow-y-auto">
              {versions.map((version) => (
                <div
                  key={version.id}
                  className={`p-3 border rounded-lg ${
                    version.is_active
                      ? 'border-blue-500 bg-blue-50 dark:bg-blue-900/20'
                      : 'border-gray-200 dark:border-gray-700'
                  }`}
                >
                  <div className="flex items-center justify-between">
                    <div>
                      <div className="flex items-center gap-2">
                        <span className="font-medium text-gray-900 dark:text-gray-100">
                          Version {version.version}
                        </span>
                        {version.is_active && (
                          <span className="px-2 py-0.5 text-xs bg-blue-100 text-blue-700 dark:bg-blue-900 dark:text-blue-300 rounded">
                            Active
                          </span>
                        )}
                      </div>
                      <div className="text-sm text-gray-500 dark:text-gray-400">
                        {getCreationMethodDisplayName(version.creation_method as any)} •{' '}
                        {new Date(version.created_at).toLocaleString()}
                      </div>
                    </div>
                    {!version.is_active && (
                      <Button
                        variant="outline"
                        size="sm"
                        onClick={() => handleActivateVersion(version.id)}
                      >
                        Activate
                      </Button>
                    )}
                  </div>
                </div>
              ))}
            </div>
          )}
        </div>
      </Modal>
    </div>
  )
}

export default SystemPromptPage
