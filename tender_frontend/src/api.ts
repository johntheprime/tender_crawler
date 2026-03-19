import axios from 'axios'

export type TenderRow = {
  id: number
  project_name: string
  city: string | null
  publish_time: string | null
  winning_company: string | null
  winning_amount: string | null
  winning_contact: string | null
  inserted_time: string | null
}

export type TenderListResponse = {
  page: number
  page_size: number
  total: number
  items: TenderRow[]
}

export async function fetchTenders(params: { page: number; pageSize: number }) {
  const res = await axios.get<TenderListResponse>('/api/tenders', {
    params: { page: params.page, page_size: params.pageSize },
  })
  return res.data
}

