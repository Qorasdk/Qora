import {test,expect} from '@playwright/test';
test('actual WASM compiler checks source, exposes artifacts, tests and estimates',async({page})=>{
 const requests:string[]=[];page.on('request',r=>{if(r.method()!=='GET')requests.push(r.url());});
 await page.goto('/');await expect(page.getByRole('heading',{name:'Source checks passed'})).toBeVisible({timeout:30000});
 await page.getByRole('tab',{name:'Rust',exact:true}).click();await expect(page.getByTestId('rust-output')).toContainText('checked_add');
 const downloaded=page.waitForEvent('download');await page.getByRole('button',{name:'Download .rs'}).click();expect((await downloaded).suggestedFilename()).toBe('program.rs');
 await page.getByRole('tab',{name:'Tests',exact:true}).click();await page.getByRole('button',{name:'Run source tests'}).click();await expect(page.getByText('TESTED_SUBSET',{exact:true})).toBeVisible();
 await page.getByRole('button',{name:/Counter Solana program source/}).click();await page.getByRole('tab',{name:'IDL',exact:true}).click();await expect(page.getByTestId('idl-output')).toContainText('instructions');
 await page.getByRole('tab',{name:'Size',exact:true}).click();await expect(page.locator('.size-card').first()).toBeVisible();expect(requests).toEqual([]);
 await page.screenshot({path:'../../reports/release/playground-desktop.png',fullPage:true});
});
test('invalid source gets real diagnostics and source is rendered as data',async({page})=>{
 await page.goto('/');await expect(page.getByRole('heading',{name:'Source checks passed'})).toBeVisible({timeout:30000});
 await page.locator('.monaco-editor').first().click();await page.keyboard.press('ControlOrMeta+A');await page.keyboard.insertText('program Broken { function f() -> u64 { return missing; } }');
 await expect(page.locator('.diagnostic')).toContainText('undefined variable');await expect(page.getByRole('status')).toContainText('Needs attention');
});
test('small screens retain editor and compiler controls',async({page})=>{
 await page.setViewportSize({width:390,height:844});await page.goto('/');await expect(page.getByRole('heading',{name:'Source checks passed'})).toBeVisible({timeout:30000});await expect(page.getByRole('button',{name:'Check source'})).toBeVisible();expect(await page.evaluate(()=>document.documentElement.scrollWidth<=innerWidth)).toBe(true);await page.screenshot({path:'../../reports/release/playground-mobile.png',fullPage:true});
});
