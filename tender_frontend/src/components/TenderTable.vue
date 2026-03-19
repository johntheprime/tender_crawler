<script setup lang="ts">
import { onMounted, ref } from 'vue'
import { ElMessage } from 'element-plus'
import { fetchTenders, type TenderRow } from '../api'

const loading = ref(false)
const page = ref(1)
const pageSize = ref(20)
const total = ref(0)
const items = ref<TenderRow[]>([])

async function load() {
  loading.value = true
  try {
    const data = await fetchTenders({ page: page.value, pageSize: pageSize.value })
    items.value = data.items
    total.value = data.total
    page.value = data.page
    pageSize.value = data.page_size
  } catch (e: any) {
    ElMessage.error(e?.message ?? 'Failed to load data')
  } finally {
    loading.value = false
  }
}

function onSizeChange(size: number) {
  pageSize.value = size
  page.value = 1
  void load()
}

function onCurrentChange(p: number) {
  page.value = p
  void load()
}

onMounted(() => {
  void load()
})
</script>

<template>
  <el-card>
    <template #header>
      <div style="display: flex; align-items: center; justify-content: space-between">
        <div>tender_records</div>
        <el-button :loading="loading" type="primary" @click="load">Refresh</el-button>
      </div>
    </template>

    <el-table :data="items" v-loading="loading" stripe border style="width: 100%">
      <el-table-column prop="id" label="ID" width="110" />
      <el-table-column prop="project_name" label="项目名称" min-width="300" show-overflow-tooltip />
      <el-table-column prop="city" label="城市" width="160" show-overflow-tooltip />
      <el-table-column prop="publish_time" label="公布时间" width="180" />
      <el-table-column prop="winning_company" label="中标单位" min-width="240" show-overflow-tooltip />
      <el-table-column prop="winning_amount" label="中标金额" width="120" />
      <el-table-column prop="winning_contact" label="中标联系人" min-width="240" show-overflow-tooltip />
      <el-table-column prop="inserted_time" label="插入时间" width="180" />
    </el-table>

    <div style="display: flex; justify-content: center; margin-top: 16px">
      <el-pagination
        background
        layout="total, sizes, prev, pager, next, jumper"
        :total="total"
        :current-page="page"
        :page-size="pageSize"
        :page-sizes="[10, 20, 50, 100, 200]"
        @size-change="onSizeChange"
        @current-change="onCurrentChange"
      />
    </div>
  </el-card>
</template>

