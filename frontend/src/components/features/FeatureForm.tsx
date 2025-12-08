// P7-030: FeatureForm - Create/Edit feature form
import { useState, useEffect } from 'react'
import { Button } from '@/components/ui/Button'
import { Input } from '@/components/ui/Input'
import type { Feature, CreateFeatureRequest, UpdateFeatureRequest, FeatureCriticality } from '@/types/feature'

interface FeatureFormProps {
  feature?: Feature
  onSave: (data: CreateFeatureRequest | UpdateFeatureRequest) => Promise<void>
  onCancel: () => void
  isLoading?: boolean
}

const CRITICALITY_OPTIONS: { value: FeatureCriticality; label: string }[] = [
  { value: 'critical', label: 'Critical' },
  { value: 'high', label: 'High' },
  { value: 'medium', label: 'Medium' },
  { value: 'low', label: 'Low' },
]

export function FeatureForm({ feature, onSave, onCancel, isLoading }: FeatureFormProps) {
  const isEditing = !!feature

  const [code, setCode] = useState(feature?.code || '')
  const [name, setName] = useState(feature?.name || '')
  const [description, setDescription] = useState(feature?.description || '')
  const [criticality, setCriticality] = useState<FeatureCriticality>(feature?.criticality || 'medium')
  const [ownerTeam, setOwnerTeam] = useState(feature?.owner_team || '')
  const [packagePatterns, setPackagePatterns] = useState(feature?.package_patterns?.join('\n') || '')
  const [keywords, setKeywords] = useState(feature?.keywords?.join(', ') || '')
  const [errors, setErrors] = useState<Record<string, string>>({})

  useEffect(() => {
    if (feature) {
      setCode(feature.code)
      setName(feature.name)
      setDescription(feature.description)
      setCriticality(feature.criticality)
      setOwnerTeam(feature.owner_team || '')
      setPackagePatterns(feature.package_patterns?.join('\n') || '')
      setKeywords(feature.keywords?.join(', ') || '')
    }
  }, [feature])

  const validate = (): boolean => {
    const newErrors: Record<string, string> = {}

    if (!isEditing && !code.trim()) {
      newErrors.code = 'Feature code is required'
    } else if (!isEditing && !/^[A-Z][A-Z0-9_]*$/.test(code)) {
      newErrors.code = 'Code must be uppercase letters, numbers, and underscores (e.g., USER_AUTH)'
    }

    if (!name.trim()) {
      newErrors.name = 'Feature name is required'
    }

    if (!description.trim()) {
      newErrors.description = 'Description is required'
    }

    setErrors(newErrors)
    return Object.keys(newErrors).length === 0
  }

  const handleSubmit = async (e: React.FormEvent) => {
    e.preventDefault()
    if (!validate()) return

    const patterns = packagePatterns
      .split('\n')
      .map(p => p.trim())
      .filter(Boolean)

    const keywordList = keywords
      .split(',')
      .map(k => k.trim())
      .filter(Boolean)

    if (isEditing) {
      const updateData: UpdateFeatureRequest = {
        name: name.trim(),
        description: description.trim(),
        criticality,
        owner_team: ownerTeam.trim() || undefined,
        package_patterns: patterns,
        keywords: keywordList,
      }
      await onSave(updateData)
    } else {
      const createData: CreateFeatureRequest = {
        code: code.trim(),
        name: name.trim(),
        description: description.trim(),
        criticality,
        owner_team: ownerTeam.trim() || undefined,
        package_patterns: patterns,
        keywords: keywordList,
      }
      await onSave(createData)
    }
  }

  return (
    <form onSubmit={handleSubmit} className="space-y-4">
      {/* Code (only for create) */}
      {!isEditing && (
        <div>
          <label className="block text-sm font-medium text-gray-700 dark:text-gray-300 mb-1">
            Feature Code *
          </label>
          <Input
            value={code}
            onChange={(e) => setCode(e.target.value.toUpperCase())}
            placeholder="e.g., USER_AUTH"
            className="font-mono"
            disabled={isLoading}
          />
          {errors.code && (
            <p className="mt-1 text-sm text-red-500">{errors.code}</p>
          )}
          <p className="mt-1 text-xs text-gray-500">
            Unique identifier. Use uppercase letters, numbers, and underscores.
          </p>
        </div>
      )}

      {/* Name */}
      <div>
        <label className="block text-sm font-medium text-gray-700 dark:text-gray-300 mb-1">
          Display Name *
        </label>
        <Input
          value={name}
          onChange={(e) => setName(e.target.value)}
          placeholder="e.g., User Authentication"
          disabled={isLoading}
        />
        {errors.name && (
          <p className="mt-1 text-sm text-red-500">{errors.name}</p>
        )}
      </div>

      {/* Description */}
      <div>
        <label className="block text-sm font-medium text-gray-700 dark:text-gray-300 mb-1">
          Description *
        </label>
        <textarea
          value={description}
          onChange={(e) => setDescription(e.target.value)}
          placeholder="Describe what this feature does and its business purpose..."
          className="w-full px-3 py-2 border border-gray-300 dark:border-gray-600 rounded-md bg-white dark:bg-gray-800 text-gray-900 dark:text-gray-100 min-h-[80px]"
          disabled={isLoading}
        />
        {errors.description && (
          <p className="mt-1 text-sm text-red-500">{errors.description}</p>
        )}
      </div>

      {/* Criticality */}
      <div>
        <label className="block text-sm font-medium text-gray-700 dark:text-gray-300 mb-1">
          Business Criticality
        </label>
        <select
          value={criticality}
          onChange={(e) => setCriticality(e.target.value as FeatureCriticality)}
          className="w-full px-3 py-2 border border-gray-300 dark:border-gray-600 rounded-md bg-white dark:bg-gray-800"
          disabled={isLoading}
        >
          {CRITICALITY_OPTIONS.map((opt) => (
            <option key={opt.value} value={opt.value}>
              {opt.label}
            </option>
          ))}
        </select>
      </div>

      {/* Owner Team */}
      <div>
        <label className="block text-sm font-medium text-gray-700 dark:text-gray-300 mb-1">
          Owner Team
        </label>
        <Input
          value={ownerTeam}
          onChange={(e) => setOwnerTeam(e.target.value)}
          placeholder="e.g., Platform Team"
          disabled={isLoading}
        />
      </div>

      {/* Package Patterns */}
      <div>
        <label className="block text-sm font-medium text-gray-700 dark:text-gray-300 mb-1">
          Package Patterns
        </label>
        <textarea
          value={packagePatterns}
          onChange={(e) => setPackagePatterns(e.target.value)}
          placeholder="com.example.auth.*&#10;com.example.user.*"
          className="w-full px-3 py-2 border border-gray-300 dark:border-gray-600 rounded-md bg-white dark:bg-gray-800 text-gray-900 dark:text-gray-100 font-mono text-sm min-h-[80px]"
          disabled={isLoading}
        />
        <p className="mt-1 text-xs text-gray-500">
          One pattern per line. Use * for wildcards. Classes matching these patterns will be auto-assigned.
        </p>
      </div>

      {/* Keywords */}
      <div>
        <label className="block text-sm font-medium text-gray-700 dark:text-gray-300 mb-1">
          Keywords
        </label>
        <Input
          value={keywords}
          onChange={(e) => setKeywords(e.target.value)}
          placeholder="auth, login, authentication, JWT"
          disabled={isLoading}
        />
        <p className="mt-1 text-xs text-gray-500">
          Comma-separated keywords for LLM-based assignment.
        </p>
      </div>

      {/* Actions */}
      <div className="flex justify-end gap-2 pt-4 border-t border-gray-200 dark:border-gray-700">
        <Button type="button" variant="ghost" onClick={onCancel} disabled={isLoading}>
          Cancel
        </Button>
        <Button type="submit" loading={isLoading}>
          {isEditing ? 'Save Changes' : 'Create Feature'}
        </Button>
      </div>
    </form>
  )
}

export default FeatureForm
