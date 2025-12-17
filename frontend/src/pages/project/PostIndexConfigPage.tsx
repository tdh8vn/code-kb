// P9-036: PostIndexConfigPage - Configuration page after indexing
// P9-040: Dynamic classification values from project configuration
import { useState, useCallback, useEffect } from 'react'
import { useParams, useNavigate, Link } from 'react-router-dom'
import {
  Settings,
  ListTree,
  FileText,
  Filter,
  Layers,
  ArrowLeft,
  ArrowRight,
  CheckCircle,
  AlertCircle,
} from 'lucide-react'
import { Button } from '@/components/ui/Button'
import { Tabs, TabsList, TabsTrigger, TabsContent } from '@/components/ui/Tabs'
import { FeatureListEditor } from '@/components/features'
import { AgentMdEditor } from '@/components/agent-config'
import { EnrichmentRuleEditor } from '@/components/enrichment-rules'
import { DynamicNodeTypeEditor } from '@/components/dynamic-node-types'
import { featuresApi } from '@/services/api/features'
import { agentConfigApi } from '@/services/api/agent-config'
import { projectsApi } from '@/services/api/projects'
import { classificationTemplatesApi } from '@/services/api/classification-templates'
import type { AgentConfig } from '@/types/agent-config'
import type { BulkImportFeaturesRequest, BulkImportFeaturesResponse, Feature } from '@/types/feature'

type TabId = 'features' | 'agent' | 'rules' | 'dynamic'

interface TabStatus {
  configured: boolean
  count?: number
}

export function PostIndexConfigPage() {
  const { id: projectId } = useParams<{ id: string }>()
  const navigate = useNavigate()

  const [activeTab, setActiveTab] = useState<TabId>('features')
  const [projectName, setProjectName] = useState<string>('')
  const [isLoading, setIsLoading] = useState(true)
  const [error, setError] = useState<string | null>(null)

  // Tab status tracking
  const [tabStatus, setTabStatus] = useState<Record<TabId, TabStatus>>({
    features: { configured: false, count: 0 },
    agent: { configured: false },
    rules: { configured: false, count: 0 },
    dynamic: { configured: false, count: 0 },
  })

  // Data states
  const [features, setFeatures] = useState<Feature[]>([])
  const [agentConfig, setAgentConfig] = useState<AgentConfig | null>(null)
  const [templates, setTemplates] = useState<Array<{ id: string; template_name: string; entity_type: string }>>([])
  // P9-040: Dynamic classification values
  const [availableClassifications, setAvailableClassifications] = useState<Record<string, string[]>>({})

  // Load initial data
  useEffect(() => {
    if (!projectId) return

    const loadData = async () => {
      setIsLoading(true)
      setError(null)

      try {
        // Load project info
        const projectResponse = await projectsApi.getById(projectId)
        setProjectName(projectResponse.project.name)

        // Load features
        try {
          const featuresResponse = await featuresApi.list(projectId)
          setFeatures(featuresResponse.features)
          setTabStatus(prev => ({
            ...prev,
            features: { configured: featuresResponse.features.length > 0, count: featuresResponse.features.length }
          }))
        } catch {
          // Features may not be available yet
        }

        // Load agent config
        try {
          const config = await agentConfigApi.get(projectId)
          setAgentConfig(config)
          setTabStatus(prev => ({
            ...prev,
            agent: { configured: !!config?.agent_md_content }
          }))
        } catch {
          // Config may not exist yet
        }

        // Load templates for enrichment rules
        try {
          const templatesData = await projectsApi.getEnrichmentTemplates(projectId)
          setTemplates(templatesData.map(t => ({
            id: t.id,
            template_name: t.template_name,
            entity_type: t.entity_type
          })))
        } catch {
          // Templates may not be available
        }

        // P9-040: Load classification values for this project
        try {
          const classifications = await classificationTemplatesApi.getAvailableClassifications(projectId)
          setAvailableClassifications(classifications)
        } catch {
          // Not critical - will fall back to hardcoded values
        }
      } catch (err: any) {
        setError(err.message || 'Failed to load project data')
      } finally {
        setIsLoading(false)
      }
    }

    loadData()
  }, [projectId])

  // Feature import handler
  const handleFeatureImport = useCallback(async (request: BulkImportFeaturesRequest): Promise<BulkImportFeaturesResponse> => {
    if (!projectId) throw new Error('Project ID is required')
    const result = await featuresApi.bulkImport(projectId, request)

    // Refresh features list
    const featuresData = await featuresApi.list(projectId)
    setFeatures(featuresData.features)
    setTabStatus(prev => ({
      ...prev,
      features: { configured: featuresData.features.length > 0, count: featuresData.features.length }
    }))

    return result
  }, [projectId])

  // Agent config save handler
  const handleAgentSave = useCallback(async (content: string) => {
    if (!projectId) return
    await agentConfigApi.update(projectId, { agent_md_content: content })
    setAgentConfig(prev => prev ? { ...prev, agent_md_content: content } : {
      project_id: projectId,
      agent_md_content: content,
      features_raw: null,
      created_at: Date.now(),
      updated_at: Date.now(),
    })
    setTabStatus(prev => ({
      ...prev,
      agent: { configured: !!content }
    }))
  }, [projectId])

  // Rules change handler
  const handleRulesChange = useCallback(() => {
    setTabStatus(prev => ({
      ...prev,
      rules: { configured: true, count: (prev.rules.count || 0) + 1 }
    }))
  }, [])

  // Dynamic types change handler
  const handleTypesChange = useCallback(() => {
    setTabStatus(prev => ({
      ...prev,
      dynamic: { configured: true, count: (prev.dynamic.count || 0) + 1 }
    }))
  }, [])

  // Navigation to enrichment
  const handleStartEnrichment = () => {
    navigate(`/projects/${projectId}/indexing`)
  }

  // Go back to project detail
  const handleBack = () => {
    navigate(`/projects/${projectId}`)
  }

  if (!projectId) {
    return (
      <div className="p-6 text-center">
        <AlertCircle className="h-12 w-12 text-red-500 mx-auto mb-4" />
        <p className="text-gray-600">Project ID is required</p>
      </div>
    )
  }

  if (isLoading) {
    return (
      <div className="p-6 flex items-center justify-center min-h-[400px]">
        <div className="animate-spin rounded-full h-8 w-8 border-b-2 border-blue-600" />
      </div>
    )
  }

  return (
    <div className="max-w-6xl mx-auto p-6">
      {/* Header */}
      <div className="mb-6">
        <div className="flex items-center gap-2 text-sm text-gray-500 mb-2">
          <Link to={`/projects/${projectId}`} className="hover:text-gray-700">
            {projectName || 'Project'}
          </Link>
          <span>/</span>
          <span className="text-gray-900">Post-Index Configuration</span>
        </div>
        <div className="flex items-center justify-between">
          <div className="flex items-center gap-3">
            <Settings className="h-8 w-8 text-blue-600" />
            <div>
              <h1 className="text-2xl font-bold text-gray-900">Post-Index Configuration</h1>
              <p className="text-sm text-gray-500">
                Configure features, agent.md, enrichment rules, and dynamic node types before enrichment
              </p>
            </div>
          </div>
          <div className="flex items-center gap-3">
            <Button variant="outline" onClick={handleBack}>
              <ArrowLeft className="h-4 w-4 mr-2" />
              Back to Project
            </Button>
            <Button onClick={handleStartEnrichment}>
              Start Enrichment
              <ArrowRight className="h-4 w-4 ml-2" />
            </Button>
          </div>
        </div>
      </div>

      {/* Error display */}
      {error && (
        <div className="mb-6 bg-red-50 border border-red-200 rounded-lg p-4 flex items-start gap-3">
          <AlertCircle className="h-5 w-5 text-red-500 flex-shrink-0 mt-0.5" />
          <div>
            <h4 className="font-medium text-red-800">Error</h4>
            <p className="text-sm text-red-700">{error}</p>
          </div>
        </div>
      )}

      {/* Configuration status summary */}
      <div className="mb-6 grid grid-cols-4 gap-4">
        {[
          { id: 'features' as TabId, label: 'Features', icon: ListTree },
          { id: 'agent' as TabId, label: 'Agent.md', icon: FileText },
          { id: 'rules' as TabId, label: 'Enrichment Rules', icon: Filter },
          { id: 'dynamic' as TabId, label: 'Dynamic Nodes', icon: Layers },
        ].map(({ id, label, icon: Icon }) => (
          <button
            key={id}
            onClick={() => setActiveTab(id)}
            className={`p-4 rounded-lg border transition-colors text-left ${
              activeTab === id
                ? 'border-blue-500 bg-blue-50'
                : 'border-gray-200 bg-white hover:border-gray-300'
            }`}
          >
            <div className="flex items-center justify-between mb-2">
              <Icon className={`h-5 w-5 ${activeTab === id ? 'text-blue-600' : 'text-gray-400'}`} />
              {tabStatus[id].configured ? (
                <CheckCircle className="h-4 w-4 text-green-500" />
              ) : (
                <div className="h-4 w-4 rounded-full border-2 border-gray-300" />
              )}
            </div>
            <h3 className={`font-medium ${activeTab === id ? 'text-blue-900' : 'text-gray-900'}`}>
              {label}
            </h3>
            {tabStatus[id].count !== undefined && (
              <p className="text-xs text-gray-500 mt-1">
                {tabStatus[id].count} configured
              </p>
            )}
          </button>
        ))}
      </div>

      {/* Tabbed content */}
      <div className="bg-white rounded-lg border border-gray-200 shadow-sm">
        <Tabs defaultValue="features" onChange={(value) => setActiveTab(value as TabId)}>
          <TabsList className="border-b border-gray-200">
            <TabsTrigger value="features">
              <ListTree className="h-4 w-4 mr-2" />
              Features
            </TabsTrigger>
            <TabsTrigger value="agent">
              <FileText className="h-4 w-4 mr-2" />
              Agent.md
            </TabsTrigger>
            <TabsTrigger value="rules">
              <Filter className="h-4 w-4 mr-2" />
              Enrichment Rules
            </TabsTrigger>
            <TabsTrigger value="dynamic">
              <Layers className="h-4 w-4 mr-2" />
              Dynamic Nodes
            </TabsTrigger>
          </TabsList>

          <TabsContent value="features" className="p-6">
            <FeatureListEditor
              onImport={handleFeatureImport}
              onImportComplete={() => {}}
              existingFeaturesCount={features.length}
            />
          </TabsContent>

          <TabsContent value="agent" className="p-6">
            <AgentMdEditor
              config={agentConfig}
              onSave={handleAgentSave}
              isLoading={false}
            />
          </TabsContent>

          <TabsContent value="rules" className="p-6">
            <EnrichmentRuleEditor
              projectId={projectId}
              templates={templates}
              onRulesChange={handleRulesChange}
              availableClassifications={availableClassifications}
            />
          </TabsContent>

          <TabsContent value="dynamic" className="p-6">
            <DynamicNodeTypeEditor
              projectId={projectId}
              onTypesChange={handleTypesChange}
            />
          </TabsContent>
        </Tabs>
      </div>

      {/* Help section */}
      <div className="mt-6 bg-gray-50 rounded-lg border border-gray-200 p-4">
        <h3 className="font-medium text-gray-900 mb-2">Configuration Guide</h3>
        <div className="grid grid-cols-2 gap-4 text-sm text-gray-600">
          <div>
            <h4 className="font-medium text-gray-800 mb-1">Features</h4>
            <p>Define business features to group and categorize code entities during enrichment.</p>
          </div>
          <div>
            <h4 className="font-medium text-gray-800 mb-1">Agent.md</h4>
            <p>Configure project context for AI agents, including architecture and conventions.</p>
          </div>
          <div>
            <h4 className="font-medium text-gray-800 mb-1">Enrichment Rules</h4>
            <p>Set rules to apply specific templates based on file paths or entity types.</p>
          </div>
          <div>
            <h4 className="font-medium text-gray-800 mb-1">Dynamic Nodes</h4>
            <p>Define extraction rules for non-indexed files (HTML, config, etc.).</p>
          </div>
        </div>
      </div>
    </div>
  )
}
