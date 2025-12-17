// Standalone page for Enrichment Rules
// P9-040: Dynamic classification values from project configuration
import { useParams, Link } from 'react-router-dom'
import { useEffect, useState } from 'react'
import { Layout } from '@/components/layout'
import { EnrichmentRuleEditor } from '@/components/enrichment-rules'
import { enrichmentTemplatesApi } from '@/services/api/enrichment-templates'
import { classificationTemplatesApi } from '@/services/api/classification-templates'
import { ArrowLeft } from 'lucide-react'

interface Template {
  id: string
  template_name: string
  entity_type: string
}

export function EnrichmentRulesPage() {
  const { id: projectId } = useParams<{ id: string }>()
  const [templates, setTemplates] = useState<Template[]>([])
  // P9-040: Dynamic classification values
  const [availableClassifications, setAvailableClassifications] = useState<Record<string, string[]>>({})

  useEffect(() => {
    if (projectId) {
      loadTemplates()
      loadAvailableClassifications()
    }
  }, [projectId])

  const loadTemplates = async () => {
    if (!projectId) return
    try {
      const data = await enrichmentTemplatesApi.list(projectId)
      setTemplates(data.map((t: any) => ({
        id: t.id,
        template_name: t.template_name,
        entity_type: t.entity_type,
      })))
    } catch (e) {
      console.error('Failed to load templates:', e)
    }
  }

  // P9-040: Load available classification values for this project
  const loadAvailableClassifications = async () => {
    if (!projectId) return
    try {
      const classifications = await classificationTemplatesApi.getAvailableClassifications(projectId)
      setAvailableClassifications(classifications)
    } catch (e) {
      console.error('Failed to load classifications:', e)
      // Not critical - will fall back to hardcoded values
    }
  }

  if (!projectId) {
    return (
      <Layout>
        <div className="text-center py-12 text-red-500">Project ID is required</div>
      </Layout>
    )
  }

  return (
    <Layout>
      <div className="max-w-4xl mx-auto">
        {/* Back link */}
        <Link
          to={`/projects/${projectId}`}
          className="inline-flex items-center text-sm text-gray-500 hover:text-gray-700 mb-4"
        >
          <ArrowLeft className="h-4 w-4 mr-1" />
          Back to Project
        </Link>

        {/* Header */}
        <div className="mb-6">
          <h1 className="text-2xl font-bold text-gray-900">Enrichment Rules</h1>
          <p className="text-gray-600 mt-1">
            Define rules to control which enrichment template is used for different files and node types
          </p>
        </div>

        {/* Editor */}
        <div className="bg-white border border-gray-200 rounded-lg p-6">
          <EnrichmentRuleEditor
            projectId={projectId}
            templates={templates}
            onRulesChange={loadTemplates}
            availableClassifications={availableClassifications}
          />
        </div>
      </div>
    </Layout>
  )
}

export default EnrichmentRulesPage
