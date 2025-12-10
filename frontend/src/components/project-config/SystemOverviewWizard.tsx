// P7-014: SystemOverviewWizard - Multi-step configuration wizard
import { useState } from 'react'
import { Button } from '@/components/ui/Button'
import type { ProjectConfig, UpdateProjectConfigRequest } from '@/types/project'

// Tag input component - defined outside to prevent re-creation on each render
interface TagInputProps {
  label: string
  placeholder: string
  value: string
  onChange: (v: string) => void
  tags: string[]
  onAddTag: () => void
  onRemoveTag: (tag: string) => void
  onKeyDown: (e: React.KeyboardEvent) => void
}

function TagInput({
  label,
  placeholder,
  value,
  onChange,
  tags,
  onAddTag,
  onRemoveTag,
  onKeyDown,
}: TagInputProps) {
  return (
    <div className="space-y-3">
      <label className="block text-sm font-medium text-gray-700 dark:text-gray-300">
        {label}
      </label>
      <div className="flex gap-2">
        <input
          type="text"
          value={value}
          onChange={(e) => onChange(e.target.value)}
          onKeyDown={onKeyDown}
          placeholder={placeholder}
          className="flex-1 px-3 py-2 border border-gray-300 dark:border-gray-600 rounded-md bg-white dark:bg-gray-800 text-gray-900 dark:text-gray-100"
        />
        <Button type="button" variant="outline" onClick={onAddTag}>
          Add
        </Button>
      </div>
      {tags.length > 0 && (
        <div className="flex flex-wrap gap-2">
          {tags.map((tag) => (
            <span
              key={tag}
              className="inline-flex items-center gap-1 px-3 py-1 bg-blue-100 dark:bg-blue-900/30 text-blue-800 dark:text-blue-300 rounded-full text-sm"
            >
              {tag}
              <button
                type="button"
                onClick={() => onRemoveTag(tag)}
                className="text-blue-600 dark:text-blue-400 hover:text-blue-800 dark:hover:text-blue-200"
              >
                <svg className="w-4 h-4" fill="none" viewBox="0 0 24 24" stroke="currentColor">
                  <path strokeLinecap="round" strokeLinejoin="round" strokeWidth={2} d="M6 18L18 6M6 6l12 12" />
                </svg>
              </button>
            </span>
          ))}
        </div>
      )}
    </div>
  )
}

interface SystemOverviewWizardProps {
  initialConfig?: ProjectConfig | null
  onSave: (data: UpdateProjectConfigRequest) => Promise<void>
  onCancel?: () => void
  isLoading?: boolean
}

type WizardStep = 'overview' | 'tech_stack' | 'domains' | 'components' | 'review'

const STEPS: { key: WizardStep; title: string; description: string }[] = [
  { key: 'overview', title: 'System Overview', description: 'Describe your system architecture' },
  { key: 'tech_stack', title: 'Tech Stack', description: 'List the technologies used' },
  { key: 'domains', title: 'Business Domains', description: 'Define business areas' },
  { key: 'components', title: 'Critical Components', description: 'Identify key components' },
  { key: 'review', title: 'Review', description: 'Review your configuration' },
]

export function SystemOverviewWizard({
  initialConfig,
  onSave,
  onCancel,
  isLoading,
}: SystemOverviewWizardProps) {
  const [currentStep, setCurrentStep] = useState<WizardStep>('overview')
  const [saving, setSaving] = useState(false)

  // Form state
  const [systemOverview, setSystemOverview] = useState(initialConfig?.system_overview || '')
  const [techStack, setTechStack] = useState<string[]>(initialConfig?.tech_stack || [])
  const [businessDomains, setBusinessDomains] = useState<string[]>(initialConfig?.business_domains || [])
  const [criticalComponents, setCriticalComponents] = useState<string[]>(initialConfig?.critical_components || [])

  // Tag input state
  const [techInput, setTechInput] = useState('')
  const [domainInput, setDomainInput] = useState('')
  const [componentInput, setComponentInput] = useState('')

  const currentStepIndex = STEPS.findIndex(s => s.key === currentStep)

  const goToNext = () => {
    const nextIndex = currentStepIndex + 1
    if (nextIndex < STEPS.length) {
      setCurrentStep(STEPS[nextIndex].key)
    }
  }

  const goToPrev = () => {
    const prevIndex = currentStepIndex - 1
    if (prevIndex >= 0) {
      setCurrentStep(STEPS[prevIndex].key)
    }
  }

  const handleSave = async () => {
    setSaving(true)
    try {
      await onSave({
        system_overview: systemOverview || undefined,
        tech_stack: techStack.length > 0 ? techStack : undefined,
        business_domains: businessDomains.length > 0 ? businessDomains : undefined,
        critical_components: criticalComponents.length > 0 ? criticalComponents : undefined,
      })
    } finally {
      setSaving(false)
    }
  }

  const addTag = (
    value: string,
    list: string[],
    setList: (v: string[]) => void,
    setInput: (v: string) => void
  ) => {
    const trimmed = value.trim()
    if (trimmed && !list.includes(trimmed)) {
      setList([...list, trimmed])
    }
    setInput('')
  }

  const removeTag = (value: string, list: string[], setList: (v: string[]) => void) => {
    setList(list.filter(t => t !== value))
  }

  const handleKeyDown = (
    e: React.KeyboardEvent,
    value: string,
    list: string[],
    setList: (v: string[]) => void,
    setInput: (v: string) => void
  ) => {
    if (e.key === 'Enter' || e.key === ',') {
      e.preventDefault()
      addTag(value, list, setList, setInput)
    }
  }

  const renderStepContent = () => {
    switch (currentStep) {
      case 'overview':
        return (
          <div className="space-y-4">
            <div>
              <label className="block text-sm font-medium text-gray-700 dark:text-gray-300 mb-2">
                System Overview
              </label>
              <textarea
                value={systemOverview}
                onChange={(e) => setSystemOverview(e.target.value)}
                placeholder="Describe your system architecture, main purpose, and high-level design decisions..."
                className="w-full px-3 py-2 border border-gray-300 dark:border-gray-600 rounded-md bg-white dark:bg-gray-800 text-gray-900 dark:text-gray-100"
                rows={8}
              />
              <p className="mt-2 text-sm text-gray-500 dark:text-gray-400">
                This description helps the AI understand your codebase context for better enrichment and queries.
              </p>
            </div>
          </div>
        )

      case 'tech_stack':
        return (
          <div className="space-y-4">
            <TagInput
              label="Technologies"
              placeholder="e.g., React, TypeScript, PostgreSQL..."
              value={techInput}
              onChange={setTechInput}
              tags={techStack}
              onAddTag={() => addTag(techInput, techStack, setTechStack, setTechInput)}
              onRemoveTag={(tag) => removeTag(tag, techStack, setTechStack)}
              onKeyDown={(e) => handleKeyDown(e, techInput, techStack, setTechStack, setTechInput)}
            />
            <p className="text-sm text-gray-500 dark:text-gray-400">
              Add all technologies, frameworks, and tools used in your project. Press Enter or comma to add.
            </p>

            {/* Quick add suggestions */}
            <div className="pt-4 border-t border-gray-200 dark:border-gray-700">
              <p className="text-sm font-medium text-gray-700 dark:text-gray-300 mb-2">
                Common technologies:
              </p>
              <div className="flex flex-wrap gap-2">
                {['React', 'Vue', 'Angular', 'Node.js', 'Python', 'Java', 'Go', 'Rust', 'PostgreSQL', 'MySQL', 'MongoDB', 'Redis', 'Docker', 'Kubernetes', 'AWS', 'GraphQL', 'REST API']
                  .filter(t => !techStack.includes(t))
                  .slice(0, 10)
                  .map(tech => (
                    <button
                      key={tech}
                      type="button"
                      onClick={() => setTechStack([...techStack, tech])}
                      className="px-2 py-1 text-sm border border-gray-300 dark:border-gray-600 rounded hover:bg-gray-100 dark:hover:bg-gray-700 text-gray-700 dark:text-gray-300"
                    >
                      + {tech}
                    </button>
                  ))}
              </div>
            </div>
          </div>
        )

      case 'domains':
        return (
          <div className="space-y-4">
            <TagInput
              label="Business Domains"
              placeholder="e.g., User Management, Payments, Inventory..."
              value={domainInput}
              onChange={setDomainInput}
              tags={businessDomains}
              onAddTag={() => addTag(domainInput, businessDomains, setBusinessDomains, setDomainInput)}
              onRemoveTag={(tag) => removeTag(tag, businessDomains, setBusinessDomains)}
              onKeyDown={(e) => handleKeyDown(e, domainInput, businessDomains, setBusinessDomains, setDomainInput)}
            />
            <p className="text-sm text-gray-500 dark:text-gray-400">
              Define the main business areas your application covers. This helps organize code by feature.
            </p>
          </div>
        )

      case 'components':
        return (
          <div className="space-y-4">
            <TagInput
              label="Critical Components"
              placeholder="e.g., AuthService, PaymentGateway, DatabaseManager..."
              value={componentInput}
              onChange={setComponentInput}
              tags={criticalComponents}
              onAddTag={() => addTag(componentInput, criticalComponents, setCriticalComponents, setComponentInput)}
              onRemoveTag={(tag) => removeTag(tag, criticalComponents, setCriticalComponents)}
              onKeyDown={(e) => handleKeyDown(e, componentInput, criticalComponents, setCriticalComponents, setComponentInput)}
            />
            <p className="text-sm text-gray-500 dark:text-gray-400">
              Identify the most important classes, modules, or services in your codebase.
            </p>
          </div>
        )

      case 'review':
        return (
          <div className="space-y-6">
            <div>
              <h4 className="text-sm font-medium text-gray-700 dark:text-gray-300 mb-2">
                System Overview
              </h4>
              <div className="p-3 bg-gray-50 dark:bg-gray-800/50 rounded-md text-sm text-gray-600 dark:text-gray-400">
                {systemOverview || <span className="italic">Not provided</span>}
              </div>
            </div>

            <div>
              <h4 className="text-sm font-medium text-gray-700 dark:text-gray-300 mb-2">
                Tech Stack ({techStack.length})
              </h4>
              {techStack.length > 0 ? (
                <div className="flex flex-wrap gap-2">
                  {techStack.map((tech) => (
                    <span key={tech} className="px-2 py-1 bg-blue-100 dark:bg-blue-900/30 text-blue-800 dark:text-blue-300 rounded text-sm">
                      {tech}
                    </span>
                  ))}
                </div>
              ) : (
                <p className="text-sm text-gray-500 italic">Not provided</p>
              )}
            </div>

            <div>
              <h4 className="text-sm font-medium text-gray-700 dark:text-gray-300 mb-2">
                Business Domains ({businessDomains.length})
              </h4>
              {businessDomains.length > 0 ? (
                <div className="flex flex-wrap gap-2">
                  {businessDomains.map((domain) => (
                    <span key={domain} className="px-2 py-1 bg-green-100 dark:bg-green-900/30 text-green-800 dark:text-green-300 rounded text-sm">
                      {domain}
                    </span>
                  ))}
                </div>
              ) : (
                <p className="text-sm text-gray-500 italic">Not provided</p>
              )}
            </div>

            <div>
              <h4 className="text-sm font-medium text-gray-700 dark:text-gray-300 mb-2">
                Critical Components ({criticalComponents.length})
              </h4>
              {criticalComponents.length > 0 ? (
                <div className="flex flex-wrap gap-2">
                  {criticalComponents.map((component) => (
                    <span key={component} className="px-2 py-1 bg-purple-100 dark:bg-purple-900/30 text-purple-800 dark:text-purple-300 rounded text-sm">
                      {component}
                    </span>
                  ))}
                </div>
              ) : (
                <p className="text-sm text-gray-500 italic">Not provided</p>
              )}
            </div>
          </div>
        )
    }
  }

  return (
    <div className="space-y-6">
      {/* Step indicator */}
      <div className="flex items-center justify-between">
        {STEPS.map((step, index) => (
          <div key={step.key} className="flex items-center">
            <button
              type="button"
              onClick={() => setCurrentStep(step.key)}
              className={`flex items-center justify-center w-8 h-8 rounded-full text-sm font-medium transition-colors ${
                index <= currentStepIndex
                  ? 'bg-blue-500 text-white'
                  : 'bg-gray-200 dark:bg-gray-700 text-gray-500 dark:text-gray-400'
              }`}
            >
              {index + 1}
            </button>
            {index < STEPS.length - 1 && (
              <div
                className={`w-12 sm:w-20 h-1 mx-2 rounded ${
                  index < currentStepIndex
                    ? 'bg-blue-500'
                    : 'bg-gray-200 dark:bg-gray-700'
                }`}
              />
            )}
          </div>
        ))}
      </div>

      {/* Step info */}
      <div className="text-center">
        <h3 className="text-lg font-medium text-gray-900 dark:text-gray-100">
          {STEPS[currentStepIndex].title}
        </h3>
        <p className="text-sm text-gray-500 dark:text-gray-400">
          {STEPS[currentStepIndex].description}
        </p>
      </div>

      {/* Step content */}
      <div className="min-h-[300px] p-4 border border-gray-200 dark:border-gray-700 rounded-lg bg-white dark:bg-gray-800">
        {renderStepContent()}
      </div>

      {/* Navigation buttons */}
      <div className="flex items-center justify-between pt-4 border-t border-gray-200 dark:border-gray-700">
        <div>
          {onCancel && (
            <Button variant="ghost" onClick={onCancel} disabled={isLoading || saving}>
              Cancel
            </Button>
          )}
        </div>

        <div className="flex gap-2">
          {currentStepIndex > 0 && (
            <Button variant="outline" onClick={goToPrev} disabled={isLoading || saving}>
              Previous
            </Button>
          )}

          {currentStep === 'review' ? (
            <Button onClick={handleSave} loading={isLoading || saving}>
              Save Configuration
            </Button>
          ) : (
            <Button onClick={goToNext}>
              Next
            </Button>
          )}
        </div>
      </div>
    </div>
  )
}

export default SystemOverviewWizard
