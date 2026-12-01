import { invoke } from '@tauri-apps/api/core'
import type {
  ClearHistoryResponse,
  ConsultationRecord,
  ListConsultationResponse,
  NewConsultationRecord,
} from '~/types/consultation'

export function listConsultationRecords(
  limit: number,
  offset: number,
): Promise<ListConsultationResponse> {
  return invoke<ListConsultationResponse>('list_consultation_records', {
    limit,
    offset,
  })
}

export function deleteConsultationRecord(id: string): Promise<boolean> {
  return invoke<boolean>('delete_consultation_record', { id })
}

export function clearConsultationHistory(): Promise<ClearHistoryResponse> {
  return invoke<ClearHistoryResponse>('clear_consultation_history')
}

export function saveConsultationRecord(
  record: NewConsultationRecord,
): Promise<ConsultationRecord> {
  return invoke<ConsultationRecord>('save_consultation_record', { record })
}
