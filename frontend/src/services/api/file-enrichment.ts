/**
 * File Enrichment API Service
 *
 * Provides API calls for file-level enrichment:
 * - Enrich single file (Phase 1 + Phase 2)
 * - Enrich batch of files
 * - Get unenriched files
 * - Get file enrichment data
 * - Get file relationships
 */

import { apiClient } from '@/lib/api'
import type {
  EnrichFileRequest,
  EnrichFileBatchRequest,
  FileEnrichmentResult,
  BatchFileEnrichmentResult,
  UnenrichedFilesResponse,
  FileEnrichmentDataResponse,
  FileRelationshipsResponse,
} from '../../types/enrichment'

/**
 * Enrich a single file (Phase 1 analysis + Phase 2 relationships)
 */
export async function enrichFile(
  projectId: string,
  request: EnrichFileRequest
): Promise<FileEnrichmentResult> {
  const response = await apiClient.post<FileEnrichmentResult>(
    `/projects/${projectId}/files/enrich`,
    request
  )
  return response.data
}

/**
 * Enrich multiple files in batch
 */
export async function enrichFileBatch(
  projectId: string,
  request: EnrichFileBatchRequest
): Promise<BatchFileEnrichmentResult> {
  const response = await apiClient.post<BatchFileEnrichmentResult>(
    `/projects/${projectId}/files/enrich-batch`,
    request
  )
  return response.data
}

/**
 * Get list of files that need enrichment
 */
export async function getUnenrichedFiles(
  projectId: string
): Promise<UnenrichedFilesResponse> {
  const response = await apiClient.get<UnenrichedFilesResponse>(
    `/projects/${projectId}/files/unenriched`
  )
  return response.data
}

/**
 * Get file enrichment data (Phase 1 results)
 */
export async function getFileEnrichment(
  projectId: string,
  fileQualifiedName: string
): Promise<FileEnrichmentDataResponse> {
  const encodedQn = encodeURIComponent(fileQualifiedName)
  const response = await apiClient.get<FileEnrichmentDataResponse>(
    `/projects/${projectId}/files/${encodedQn}/enrichment`
  )
  return response.data
}

/**
 * Get file relationships (Phase 2 results)
 */
export async function getFileRelationships(
  projectId: string,
  fileQualifiedName: string
): Promise<FileRelationshipsResponse> {
  const encodedQn = encodeURIComponent(fileQualifiedName)
  const response = await apiClient.get<FileRelationshipsResponse>(
    `/projects/${projectId}/files/${encodedQn}/relationships`
  )
  return response.data
}

// Export all functions as a namespace object
export const fileEnrichmentApi = {
  enrichFile,
  enrichFileBatch,
  getUnenrichedFiles,
  getFileEnrichment,
  getFileRelationships,
}

export default fileEnrichmentApi
