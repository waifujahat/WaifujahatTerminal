/*
 * Waifujahat Terminal
 * Author : waifujahat
 * Module : Terminal / Imported cmdlet discovery
 * Purpose : Accept only a bounded, session-local imported-root mask.
 */
pub(super) const ROOTS:&[&str]=&[
    "Get-Job","Get-PSSession","Get-PSSnapin","Get-PSProvider","Get-PSCallStack",
    "Get-PSBreakpoint","Get-PSHostProcessInfo","Get-TraceSource","Get-TypeData","Get-FormatData",
    "Get-EventSubscriber","Get-Event","Get-Acl","Get-HotFix","Get-Counter",
    "Get-WmiObject","Get-Certificate","Get-PfxCertificate","Get-WSManInstance","Get-NetFirewallProfile",
    "Get-NetFirewallRule","Get-NetTCPSetting","Get-NetOffloadGlobalSetting","Get-NetAdapterAdvancedProperty","Get-PnpDevice",
    "Get-PnpDeviceProperty","Get-PhysicalDisk","Get-StoragePool","Get-StorageReliabilityCounter","Get-SmbConnection",
    "Get-SmbShare","Get-BitsTransfer","Get-WindowsOptionalFeature","Get-WindowsCapability","Get-WindowsPackage",
    "Get-PSRepository","Get-Runspace",
];
pub(super) fn valid_mask(mask:u64)->bool{mask>>ROOTS.len()==0}
pub(super) fn matching<'a>(mask:u64,text:&'a str)->impl Iterator<Item=&'static str>+'a{
    ROOTS.iter().copied().enumerate().filter_map(move |(i,root)|{
        (valid_mask(mask) && mask&(1u64<<i)!=0 && root.len()>text.len()
            && root.get(..text.len()).is_some_and(|prefix|prefix.eq_ignore_ascii_case(text))).then_some(root)
    })
}
#[cfg(test)]
pub(super) fn fixture(names:&[&str])->u64{ROOTS.iter().enumerate().fold(0,|bits,(i,name)|if names.contains(name){bits|(1u64<<i)}else{bits})}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]fn cmdlet_allowlist_shape(){assert_eq!(ROOTS.len(),37);for(i,name)in ROOTS.iter().enumerate(){assert!(!ROOTS[..i].contains(name));assert!(name.starts_with("Get-"));}}
    #[test]fn cmdlet_mask_bounds(){assert!(valid_mask((1u64<<37)-1));assert!(!valid_mask(1u64<<37));assert!(!valid_mask(u64::MAX));assert_eq!(matching(u64::MAX,"Get-Jo").count(),0);}
    #[test]fn cmdlet_prefix_case_exact_absent(){let mask=fixture(&["Get-Job"]);assert_eq!(matching(mask,"get-jo").collect::<Vec<_>>(),vec!["Get-Job"]);assert_eq!(matching(mask,"Get-Job").count(),0);assert_eq!(matching(0,"Get-Jo").count(),0);}
}
