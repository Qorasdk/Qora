import {defineConfig} from '@playwright/test';
export default defineConfig({testDir:'test',timeout:60000,use:{baseURL:'http://127.0.0.1:4173',headless:true},reporter:[['list'],['json',{outputFile:'../../reports/release/playground-results.json'}]],webServer:{command:'node scripts/serve.mjs',port:4173,reuseExistingServer:false},workers:1});
