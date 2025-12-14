// P7-031: FeatureMappingDialog - Popup for defining business features before enrichment
import { useState, useEffect } from 'react'
import * as Dialog from '@radix-ui/react-dialog'
import { X, Plus, Trash2, ChevronDown, ChevronUp, Layers, AlertCircle, FileText, Upload } from 'lucide-react'
import { Button } from '@/components/ui/Button'
import { featuresApi } from '@/services/api/features'
import type { Feature, CreateFeatureRequest, FeatureCriticality } from '@/types/feature'
import { getCriticalityColor, getCriticalityDisplayName } from '@/types/feature'
import { cn } from '@/lib/utils'

type InputMode = 'form' | 'bulk'

interface FeatureMappingDialogProps {
  projectId: string
  open: boolean
  onOpenChange: (open: boolean) => void
  onComplete?: () => void
}

export function FeatureMappingDialog({
  projectId,
  open,
  onOpenChange,
  onComplete,
}: FeatureMappingDialogProps) {
  const [features, setFeatures] = useState<Feature[]>([])
  const [loading, setLoading] = useState(true)
  const [error, setError] = useState<string | null>(null)
  const [showForm, setShowForm] = useState(false)
  const [saving, setSaving] = useState(false)
  const [inputMode, setInputMode] = useState<InputMode>('form')
  const [bulkText, setBulkText] = useState('')
  const [bulkError, setBulkError] = useState<string | null>(null)

  // Form state
  const [formData, setFormData] = useState<CreateFeatureRequest>({
    code: '',
    name: '',
    description: '',
    criticality: 'medium',
    package_patterns: [],
    keywords: [],
  })
  const [patternInput, setPatternInput] = useState('')
  const [keywordInput, setKeywordInput] = useState('')

  useEffect(() => {
    if (open) {
      loadFeatures()
    }
  }, [open, projectId])

  const loadFeatures = async () => {
    setLoading(true)
    setError(null)
    try {
      const response = await featuresApi.list(projectId)
      setFeatures(response.features || [])
    } catch (e: any) {
      // Handle 404 gracefully - just means no features yet
      if (e?.response?.status === 404) {
        setFeatures([])
      } else {
        setError('Failed to load features')
        console.error(e)
      }
    } finally {
      setLoading(false)
    }
  }

  const resetForm = () => {
    setFormData({
      code: '',
      name: '',
      description: '',
      criticality: 'medium',
      package_patterns: [],
      keywords: [],
    })
    setPatternInput('')
    setKeywordInput('')
    setShowForm(false)
  }

  const handleCreate = async () => {
    if (!formData.code || !formData.name) return
    setSaving(true)
    try {
      await featuresApi.create(projectId, formData)
      resetForm()
      await loadFeatures()
    } catch (e: any) {
      console.error('Failed to create feature:', e)
      setError(e?.response?.data?.message || 'Failed to create feature')
    } finally {
      setSaving(false)
    }
  }

  const handleDelete = async (code: string) => {
    if (!confirm('Delete this feature?')) return
    try {
      await featuresApi.delete(projectId, code)
      await loadFeatures()
    } catch (e) {
      console.error('Failed to delete feature:', e)
    }
  }

  const addPattern = () => {
    if (patternInput.trim() && !formData.package_patterns?.includes(patternInput.trim())) {
      setFormData({
        ...formData,
        package_patterns: [...(formData.package_patterns || []), patternInput.trim()],
      })
      setPatternInput('')
    }
  }

  const removePattern = (pattern: string) => {
    setFormData({
      ...formData,
      package_patterns: formData.package_patterns?.filter((p) => p !== pattern) || [],
    })
  }

  const addKeyword = () => {
    if (keywordInput.trim() && !formData.keywords?.includes(keywordInput.trim())) {
      setFormData({
        ...formData,
        keywords: [...(formData.keywords || []), keywordInput.trim()],
      })
      setKeywordInput('')
    }
  }

  const removeKeyword = (keyword: string) => {
    setFormData({
      ...formData,
      keywords: formData.keywords?.filter((k) => k !== keyword) || [],
    })
  }

  // Parse bulk text and create features
  // Supported formats:
  // 1. Simple: CODE | Name | Description (one per line)
  // 2. With criticality: CODE | Name | Description | criticality
  // 3. Full: CODE | Name | Description | criticality | patterns | keywords
  const parseBulkText = (text: string): CreateFeatureRequest[] => {
    const lines = text.split('\n').filter(line => line.trim() && !line.trim().startsWith('#'))
    const features: CreateFeatureRequest[] = []

    for (const line of lines) {
      const parts = line.split('|').map(p => p.trim())
      if (parts.length < 2) continue // Need at least CODE and Name

      const code = parts[0].toUpperCase()
      const name = parts[1]
      const description = parts[2] || ''
      const criticality = (parts[3]?.toLowerCase() || 'medium') as FeatureCriticality
      const patterns = parts[4] ? parts[4].split(',').map(p => p.trim()).filter(Boolean) : []
      const keywords = parts[5] ? parts[5].split(',').map(k => k.trim()).filter(Boolean) : []

      // Validate criticality
      const validCriticalities = ['critical', 'high', 'medium', 'low']
      const finalCriticality = validCriticalities.includes(criticality) ? criticality : 'medium'

      features.push({
        code,
        name,
        description,
        criticality: finalCriticality,
        package_patterns: patterns,
        keywords,
      })
    }

    return features
  }

  const handleBulkImport = async () => {
    setBulkError(null)
    const parsedFeatures = parseBulkText(bulkText)

    if (parsedFeatures.length === 0) {
      setBulkError('No valid features found. Use format: CODE | Name | Description')
      return
    }

    setSaving(true)
    let successCount = 0
    let failedCount = 0

    for (const feature of parsedFeatures) {
      try {
        await featuresApi.create(projectId, feature)
        successCount++
      } catch (e: any) {
        failedCount++
        console.error(`Failed to create feature ${feature.code}:`, e)
      }
    }

    if (failedCount > 0) {
      setBulkError(`Created ${successCount} features, ${failedCount} failed (may already exist)`)
    } else {
      setBulkText('')
      setInputMode('form')
      setShowForm(false)
    }

    await loadFeatures()
    setSaving(false)
  }

  const handleContinue = () => {
    onComplete?.()
    onOpenChange(false)
  }

  return (
    <Dialog.Root open={open} onOpenChange={onOpenChange}>
      <Dialog.Portal>
        <Dialog.Overlay className="fixed inset-0 bg-black/50 data-[state=open]:animate-in data-[state=closed]:animate-out data-[state=closed]:fade-out-0 data-[state=open]:fade-in-0 z-50" />
        <Dialog.Content
          className={cn(
            'fixed left-[50%] top-[50%] translate-x-[-50%] translate-y-[-50%]',
            'w-full max-w-2xl max-h-[85vh] overflow-auto',
            'bg-white dark:bg-gray-900 rounded-lg shadow-xl p-6',
            'data-[state=open]:animate-in data-[state=closed]:animate-out',
            'data-[state=closed]:fade-out-0 data-[state=open]:fade-in-0',
            'data-[state=closed]:zoom-out-95 data-[state=open]:zoom-in-95',
            'focus:outline-none z-50'
          )}
        >
          {/* Header */}
          <div className="flex items-center gap-3 mb-4">
            <div className="p-2 bg-purple-100 dark:bg-purple-900/30 rounded-lg">
              <Layers className="h-5 w-5 text-purple-600 dark:text-purple-400" />
            </div>
            <div>
              <Dialog.Title className="text-lg font-semibold text-gray-900 dark:text-gray-100">
                Business Feature Mapping
              </Dialog.Title>
              <Dialog.Description className="text-sm text-gray-500 dark:text-gray-400">
                Define business features to help LLM understand your codebase context
              </Dialog.Description>
            </div>
          </div>

          {/* Close button */}
          <Dialog.Close asChild>
            <button
              className="absolute right-4 top-4 rounded-sm opacity-70 hover:opacity-100 focus:outline-none"
              aria-label="Close"
            >
              <X className="h-4 w-4" />
            </button>
          </Dialog.Close>

          {/* Info Banner */}
          <div className="bg-blue-50 dark:bg-blue-900/20 border border-blue-200 dark:border-blue-800 rounded-lg p-3 mb-4">
            <p className="text-sm text-blue-700 dark:text-blue-300">
              <strong>Tip:</strong> Business features help the LLM enrichment understand the purpose
              of each code entity. Define features like "User Authentication", "Payment Processing",
              "Report Generation" etc.
            </p>
          </div>

          {/* Content */}
          {loading ? (
            <div className="flex items-center justify-center py-8">
              <div className="animate-spin rounded-full h-8 w-8 border-b-2 border-blue-500"></div>
            </div>
          ) : error && features.length === 0 ? (
            <div className="text-center py-8">
              <AlertCircle className="h-10 w-10 text-red-500 mx-auto mb-2" />
              <p className="text-red-500">{error}</p>
              <Button variant="outline" size="sm" className="mt-2" onClick={loadFeatures}>
                Retry
              </Button>
            </div>
          ) : (
            <div className="space-y-4">
              {/* Feature List */}
              {features.length > 0 ? (
                <div className="space-y-2 max-h-64 overflow-auto">
                  {features.map((feature) => (
                    <FeatureItem
                      key={feature.code}
                      feature={feature}
                      onDelete={() => handleDelete(feature.code)}
                    />
                  ))}
                </div>
              ) : (
                <div className="text-center py-6 bg-gray-50 dark:bg-gray-800 rounded-lg">
                  <Layers className="h-10 w-10 text-gray-400 mx-auto mb-2" />
                  <p className="text-gray-500 dark:text-gray-400 mb-2">
                    No features defined yet
                  </p>
                  <p className="text-sm text-gray-400 dark:text-gray-500">
                    Add features to help LLM understand your codebase better
                  </p>
                </div>
              )}

              {/* Add Feature Form */}
              {showForm ? (
                <div className="border border-gray-200 dark:border-gray-700 rounded-lg p-4 space-y-4">
                  {/* Mode Toggle */}
                  <div className="flex items-center justify-between">
                    <h4 className="font-medium text-gray-900 dark:text-gray-100">
                      {inputMode === 'form' ? 'New Feature' : 'Bulk Import'}
                    </h4>
                    <div className="flex gap-1 bg-gray-100 dark:bg-gray-800 rounded-lg p-0.5">
                      <button
                        type="button"
                        onClick={() => setInputMode('form')}
                        className={cn(
                          'px-3 py-1 text-xs rounded-md transition-colors',
                          inputMode === 'form'
                            ? 'bg-white dark:bg-gray-700 text-gray-900 dark:text-gray-100 shadow-sm'
                            : 'text-gray-500 hover:text-gray-700 dark:hover:text-gray-300'
                        )}
                      >
                        <Plus className="h-3 w-3 inline mr-1" />
                        Single
                      </button>
                      <button
                        type="button"
                        onClick={() => setInputMode('bulk')}
                        className={cn(
                          'px-3 py-1 text-xs rounded-md transition-colors',
                          inputMode === 'bulk'
                            ? 'bg-white dark:bg-gray-700 text-gray-900 dark:text-gray-100 shadow-sm'
                            : 'text-gray-500 hover:text-gray-700 dark:hover:text-gray-300'
                        )}
                      >
                        <FileText className="h-3 w-3 inline mr-1" />
                        Bulk
                      </button>
                    </div>
                  </div>

                  {inputMode === 'bulk' ? (
                    /* Bulk Import Mode */
                    <div className="space-y-3">
                      <div className="bg-gray-50 dark:bg-gray-800 rounded-lg p-3 text-xs text-gray-600 dark:text-gray-400">
                        <p className="font-medium mb-1">Format: CODE | Name | Description | Criticality | Patterns | Keywords</p>
                        <p className="text-gray-500">
                          Each line = one feature. Use <code className="bg-gray-200 dark:bg-gray-700 px-1 rounded">|</code> as separator.
                          Patterns and Keywords use <code className="bg-gray-200 dark:bg-gray-700 px-1 rounded">,</code> as separator.
                        </p>
                        <div className="mt-2 font-mono text-[10px] bg-gray-200 dark:bg-gray-700 p-2 rounded">
                          # Example (lines starting with # are ignored)<br/>
                          AUTH | User Authentication | Login, register, JWT | high | com.app.auth.* | login, jwt, session<br/>
                          PAYMENT | Payment Processing | Stripe integration | critical | com.app.payment.* | stripe, checkout<br/>
                          REPORT | Report Generation | PDF/Excel exports | medium
                        </div>
                      </div>
                      <textarea
                        value={bulkText}
                        onChange={(e) => {
                          setBulkText(e.target.value)
                          setBulkError(null)
                        }}
                        placeholder="Paste your features here, one per line..."
                        rows={8}
                        className="w-full px-3 py-2 border border-gray-300 dark:border-gray-600 rounded-lg text-sm font-mono bg-white dark:bg-gray-800"
                      />
                      {bulkError && (
                        <p className="text-sm text-amber-600 dark:text-amber-400">{bulkError}</p>
                      )}
                      <div className="flex justify-end gap-2">
                        <Button variant="ghost" size="sm" onClick={resetForm}>
                          Cancel
                        </Button>
                        <Button
                          size="sm"
                          onClick={handleBulkImport}
                          disabled={!bulkText.trim() || saving}
                          loading={saving}
                        >
                          <Upload className="h-4 w-4 mr-1" />
                          Import Features
                        </Button>
                      </div>
                    </div>
                  ) : (
                    /* Single Feature Form Mode */
                    <>
                      <div className="grid grid-cols-2 gap-4">
                        <div>
                          <label className="block text-sm font-medium text-gray-700 dark:text-gray-300 mb-1">
                            Code *
                          </label>
                          <input
                            type="text"
                            value={formData.code}
                            onChange={(e) =>
                              setFormData({ ...formData, code: e.target.value.toUpperCase() })
                            }
                            placeholder="AUTH, PAYMENT, REPORT..."
                            className="w-full px-3 py-2 border border-gray-300 dark:border-gray-600 rounded-lg text-sm bg-white dark:bg-gray-800"
                          />
                        </div>
                        <div>
                          <label className="block text-sm font-medium text-gray-700 dark:text-gray-300 mb-1">
                            Name *
                          </label>
                          <input
                            type="text"
                            value={formData.name}
                            onChange={(e) => setFormData({ ...formData, name: e.target.value })}
                            placeholder="User Authentication"
                            className="w-full px-3 py-2 border border-gray-300 dark:border-gray-600 rounded-lg text-sm bg-white dark:bg-gray-800"
                          />
                        </div>
                      </div>

                      <div>
                        <label className="block text-sm font-medium text-gray-700 dark:text-gray-300 mb-1">
                          Description
                        </label>
                        <textarea
                          value={formData.description}
                          onChange={(e) => setFormData({ ...formData, description: e.target.value })}
                          placeholder="Handles user login, registration, and session management..."
                          rows={2}
                          className="w-full px-3 py-2 border border-gray-300 dark:border-gray-600 rounded-lg text-sm bg-white dark:bg-gray-800"
                        />
                      </div>

                      <div className="grid grid-cols-2 gap-4">
                        <div>
                          <label className="block text-sm font-medium text-gray-700 dark:text-gray-300 mb-1">
                            Criticality
                          </label>
                          <select
                            value={formData.criticality}
                            onChange={(e) =>
                              setFormData({
                                ...formData,
                                criticality: e.target.value as FeatureCriticality,
                              })
                            }
                            className="w-full px-3 py-2 border border-gray-300 dark:border-gray-600 rounded-lg text-sm bg-white dark:bg-gray-800"
                          >
                            <option value="critical">Critical</option>
                            <option value="high">High</option>
                            <option value="medium">Medium</option>
                            <option value="low">Low</option>
                          </select>
                        </div>
                        <div>
                          <label className="block text-sm font-medium text-gray-700 dark:text-gray-300 mb-1">
                            Package Patterns
                          </label>
                          <div className="flex gap-2">
                            <input
                              type="text"
                              value={patternInput}
                              onChange={(e) => setPatternInput(e.target.value)}
                              onKeyDown={(e) => e.key === 'Enter' && (e.preventDefault(), addPattern())}
                              placeholder="com.app.auth.*"
                              className="flex-1 px-3 py-2 border border-gray-300 dark:border-gray-600 rounded-lg text-sm bg-white dark:bg-gray-800"
                            />
                            <Button type="button" size="sm" variant="outline" onClick={addPattern}>
                              Add
                            </Button>
                          </div>
                          {(formData.package_patterns?.length || 0) > 0 && (
                            <div className="flex flex-wrap gap-1 mt-2">
                              {formData.package_patterns?.map((p) => (
                                <span
                                  key={p}
                                  className="inline-flex items-center gap-1 px-2 py-0.5 text-xs bg-gray-100 dark:bg-gray-700 rounded"
                                >
                                  {p}
                                  <button onClick={() => removePattern(p)} className="hover:text-red-500">
                                    <X className="h-3 w-3" />
                                  </button>
                                </span>
                              ))}
                            </div>
                          )}
                        </div>
                      </div>

                      <div>
                        <label className="block text-sm font-medium text-gray-700 dark:text-gray-300 mb-1">
                          Keywords
                        </label>
                        <div className="flex gap-2">
                          <input
                            type="text"
                            value={keywordInput}
                            onChange={(e) => setKeywordInput(e.target.value)}
                            onKeyDown={(e) => e.key === 'Enter' && (e.preventDefault(), addKeyword())}
                            placeholder="login, jwt, session..."
                            className="flex-1 px-3 py-2 border border-gray-300 dark:border-gray-600 rounded-lg text-sm bg-white dark:bg-gray-800"
                          />
                          <Button type="button" size="sm" variant="outline" onClick={addKeyword}>
                            Add
                          </Button>
                        </div>
                        {(formData.keywords?.length || 0) > 0 && (
                          <div className="flex flex-wrap gap-1 mt-2">
                            {formData.keywords?.map((k) => (
                              <span
                                key={k}
                                className="inline-flex items-center gap-1 px-2 py-0.5 text-xs bg-blue-100 dark:bg-blue-900/30 text-blue-700 dark:text-blue-300 rounded"
                              >
                                {k}
                                <button onClick={() => removeKeyword(k)} className="hover:text-red-500">
                                  <X className="h-3 w-3" />
                                </button>
                              </span>
                            ))}
                          </div>
                        )}
                      </div>

                      <div className="flex justify-end gap-2 pt-2">
                        <Button variant="ghost" size="sm" onClick={resetForm}>
                          Cancel
                        </Button>
                        <Button
                          size="sm"
                          onClick={handleCreate}
                          disabled={!formData.code || !formData.name || saving}
                          loading={saving}
                        >
                          Add Feature
                        </Button>
                      </div>
                    </>
                  )}
                </div>
              ) : (
                <Button
                  variant="outline"
                  className="w-full"
                  onClick={() => setShowForm(true)}
                >
                  <Plus className="h-4 w-4 mr-2" />
                  Add Business Feature
                </Button>
              )}
            </div>
          )}

          {/* Footer */}
          <div className="flex justify-between items-center mt-6 pt-4 border-t border-gray-200 dark:border-gray-700">
            <p className="text-sm text-gray-500">
              {features.length} feature{features.length !== 1 ? 's' : ''} defined
            </p>
            <div className="flex gap-2">
              <Button variant="ghost" onClick={() => onOpenChange(false)}>
                Skip for now
              </Button>
              <Button onClick={handleContinue}>
                Continue
              </Button>
            </div>
          </div>
        </Dialog.Content>
      </Dialog.Portal>
    </Dialog.Root>
  )
}

// Feature Item Component
interface FeatureItemProps {
  feature: Feature
  onDelete: () => void
}

function FeatureItem({ feature, onDelete }: FeatureItemProps) {
  const [expanded, setExpanded] = useState(false)

  return (
    <div className="border border-gray-200 dark:border-gray-700 rounded-lg overflow-hidden">
      <div
        className="flex items-center justify-between p-3 cursor-pointer hover:bg-gray-50 dark:hover:bg-gray-800"
        onClick={() => setExpanded(!expanded)}
      >
        <div className="flex items-center gap-3">
          <span className="font-mono text-sm font-medium text-blue-600 dark:text-blue-400">
            {feature.code}
          </span>
          <span className="text-gray-900 dark:text-gray-100">{feature.name}</span>
          <span className={cn('px-2 py-0.5 text-xs rounded', getCriticalityColor(feature.criticality))}>
            {getCriticalityDisplayName(feature.criticality)}
          </span>
        </div>
        <div className="flex items-center gap-2">
          <button
            onClick={(e) => {
              e.stopPropagation()
              onDelete()
            }}
            className="p-1 text-gray-400 hover:text-red-500"
          >
            <Trash2 className="h-4 w-4" />
          </button>
          {expanded ? (
            <ChevronUp className="h-4 w-4 text-gray-400" />
          ) : (
            <ChevronDown className="h-4 w-4 text-gray-400" />
          )}
        </div>
      </div>

      {expanded && (
        <div className="px-3 pb-3 pt-1 bg-gray-50 dark:bg-gray-800/50 text-sm">
          {feature.description && (
            <p className="text-gray-600 dark:text-gray-400 mb-2">{feature.description}</p>
          )}
          <div className="flex flex-wrap gap-4 text-xs text-gray-500">
            {feature.package_patterns.length > 0 && (
              <div>
                <span className="font-medium">Patterns:</span>{' '}
                {feature.package_patterns.join(', ')}
              </div>
            )}
            {feature.keywords.length > 0 && (
              <div>
                <span className="font-medium">Keywords:</span>{' '}
                {feature.keywords.join(', ')}
              </div>
            )}
          </div>
        </div>
      )}
    </div>
  )
}

export default FeatureMappingDialog
