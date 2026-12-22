export type Verdict="closure_ready"|"rehearsal_required"|"abstain";
export interface BraidNode{id:string;lane:"harm"|"remedy";label:string;order:number;risk:number}
export interface RecoveryVector{correction:number;preservation:number;authority:number;task_disposition:number;disclosure:number;durability:number}
export interface Result{case:{case_id:string;effects:Array<{id:string;entity:string;wrong:boolean}>;disclosures:Array<{party:string;required:boolean;delivered:boolean}>};plan:{verdict:Verdict;vector:RecoveryVector;residual_harm:number;total_seconds:number;reasons:string[];remedies:Array<{id:string;action:string;kind:string}>};braid:BraidNode[];integrations:string[];findings:string[];receipt:string;closure_pack:string;benchmark:{baseline_recall:number;candidate_recall:number;invalid_abstention:number;passed:boolean}}
export const pct=(value:number):string=>`${Math.round(value*100)}%`;
export const vectorEntries=(v:RecoveryVector):Array<[string,number]>=>[["Correction",v.correction],["Protected state",v.preservation],["Live authority",v.authority],["Task disposition",v.task_disposition],["Disclosure",v.disclosure],["Durability",v.durability]];
export const safeText=(value:string):string=>value.replace(/[<>&"']/g,(c)=>({"<":"&lt;",">":"&gt;","&":"&amp;","\"":"&quot;","'":"&#39;"}[c]??c));
