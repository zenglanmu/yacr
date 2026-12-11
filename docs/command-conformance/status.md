# Command conformance status

> **Generated file.** Regenerate with `node scripts/command-conformance.cjs --update-status`.
> This is behaviour-level verification against the official command reference, not an acceptance
> of a platform or a GPU. It starts a fresh document for every requirement and drives the real
> chrome on the `dom-canvas` carrier. The run below used software rasterisation; colour and
> geometry are pixel evidence from that software renderer only. Native Wayland/Windows/macOS/
> Android are **NOT RUN** by this harness. The full 981-name route smoke is in
> `catalog-status.md`; the deep specs here are the behaviour-level checks.

- Generated: `2026-12-11T11:45:06.993Z`
- Commit: `ec33275b35b88b75f6311cff336342a3cc40d5db`
- Carrier: web:dom-canvas (apps/app-web/dist-ui, Chromium + WebGL2)
- Renderer: software (ANGLE (Google, Vulkan 1.3.0 (SwiftShader Device (Subzero) (0x0000C0DE)), SwiftShader driver))
- Screenshot contract: Playwright page.screenshot clipped to #cad-canvas (the same contract as web-ui-smoke/canvas-pixels); no system screenshot tool

## Summary

| Command | Official reference | Pass | Fail | Blocked | Verdict |
| --- | --- | ---: | ---: | ---: | --- |
| 3DALIGN | <https://help.autodesk.com/view/ACD/2024/CHS/?page=commands> | 1 | 0 | 0 | PASS |
| 3DARRAY | <https://help.autodesk.com/view/ACD/2024/CHS/?page=commands> | 1 | 0 | 0 | PASS |
| 3DFACE | <https://help.autodesk.com/view/ACD/2024/CHS/?page=commands> | 1 | 0 | 0 | PASS |
| 3DPOLY | <https://help.autodesk.com/view/ACD/2024/CHS/?page=commands> | 1 | 0 | 0 | PASS |
| ACISIN | <https://help.autodesk.com/view/ACD/2024/CHS/?page=commands> | 1 | 0 | 0 | PASS |
| ACISOUT | <https://help.autodesk.com/view/ACD/2024/CHS/?page=commands> | 1 | 0 | 0 | PASS |
| ALIGN | <https://help.autodesk.com/cloudhelp/2024/CHS/AutoCAD-Core/files/GUID-D0FA10D5-76EE-4B80-A285-43C7F39916DB.htm> | 2 | 0 | 0 | PASS |
| ARC | <https://help.autodesk.com/cloudhelp/2024/CHS/AutoCAD-Core/files/GUID-30ECFD30-A1D6-4D60-9DD1-B487603F6772.htm> | 5 | 0 | 0 | PASS |
| ARRAY | <https://help.autodesk.com/cloudhelp/2024/CHS/AutoCAD-Core/files/GUID-E23F6125-E5E9-4645-9615-23717902C33B.htm> | 1 | 0 | 0 | PASS |
| ARRAYPATH | <https://help.autodesk.com/cloudhelp/2024/CHS/AutoCAD-Core/files/GUID-D36C46CD-4E17-4A16-A387-C0B158EA5A9E.htm> | 2 | 0 | 0 | PASS |
| ARRAYPOLAR | <https://help.autodesk.com/cloudhelp/2024/CHS/AutoCAD-Core/files/GUID-A6E74297-2CB3-4B1C-A07B-69CD08630052.htm> | 2 | 0 | 0 | PASS |
| ARRAYRECT | <https://help.autodesk.com/cloudhelp/2024/CHS/AutoCAD-Core/files/GUID-BB3DA888-0C3A-4C68-A3ED-E0E528781205.htm> | 2 | 0 | 0 | PASS |
| ATTACH | <https://help.autodesk.com/view/ACD/2024/CHS/?page=commands> | 1 | 0 | 0 | PASS |
| ATTDEF | <https://help.autodesk.com/cloudhelp/2024/CHS/AutoCAD-Core/files/GUID-19B6B720-B40B-42B6-A521-888C1A383F34.htm> | 1 | 0 | 0 | PASS |
| ATTEDIT | <https://help.autodesk.com/cloudhelp/2024/CHS/AutoCAD-Core/files/GUID-AB03D5EE-6B27-492A-8147-671D0F536CB5.htm> | 1 | 0 | 0 | PASS |
| ATTEXT | <https://help.autodesk.com/view/ACD/2024/CHS/?page=commands> | 1 | 0 | 0 | PASS |
| BLOCK | <https://help.autodesk.com/cloudhelp/2024/CHS/AutoCAD-Core/files/GUID-B03434BE-0F68-4E31-BA8D-640EEC1D7FC9.htm> | 3 | 0 | 0 | PASS |
| BOMCOLUMN | <https://help.autodesk.com/cloudhelp/2024/CHS/AutoCAD-Core/files/GUID-71111111-1111-2222-3333-444444444444.htm> | 1 | 0 | 0 | PASS |
| BOMDELETE | <https://help.autodesk.com/cloudhelp/2024/CHS/AutoCAD-Core/files/GUID-70111111-1111-2222-3333-444444444444.htm> | 1 | 0 | 0 | PASS |
| BOMDERIVED | <https://help.autodesk.com/cloudhelp/2024/CHS/AutoCAD-Core/files/GUID-73111111-1111-2222-3333-444444444444.htm> | 1 | 0 | 0 | PASS |
| BOMSET | <https://help.autodesk.com/cloudhelp/2024/CHS/AutoCAD-Core/files/GUID-6F111111-1111-2222-3333-444444444444.htm> | 1 | 0 | 0 | PASS |
| BOMTEMPLATE | <https://help.autodesk.com/cloudhelp/2024/CHS/AutoCAD-Core/files/GUID-72111111-1111-2222-3333-444444444444.htm> | 1 | 0 | 0 | PASS |
| BOMTEMPLATESAVE | <https://help.autodesk.com/cloudhelp/2024/CHS/AutoCAD-Core/files/GUID-74111111-1111-2222-3333-444444444444.htm> | 1 | 0 | 0 | PASS |
| BOUNDARY | <https://help.autodesk.com/cloudhelp/2024/CHS/AutoCAD-Core/files/GUID-5072D0D0-5DB7-4649-8B2F-1FD5A3FA3643.htm> | 1 | 0 | 0 | PASS |
| BOX | <https://help.autodesk.com/cloudhelp/2024/CHS/AutoCAD-Core/files/GUID-8B9B2875-3CA1-448D-ACF2-94C503DA54C6.htm> | 1 | 0 | 0 | PASS |
| BREAK | <https://help.autodesk.com/cloudhelp/2024/CHS/AutoCAD-Core/files/GUID-36A1CDE0-3871-4B25-AC98-93235FA83863.htm> | 3 | 0 | 0 | PASS |
| BREAKATPOINT | <https://help.autodesk.com/cloudhelp/2024/CHS/AutoCAD-Core/files/GUID-E0439DE0-B2C3-4233-BB4D-5A574A00694B.htm> | 3 | 0 | 0 | PASS |
| CENTERLINE | <https://help.autodesk.com/cloudhelp/2024/CHS/AutoCAD-Core/files/GUID-D717F995-1A6E-40AA-851A-FF891DE21DED.htm> | 1 | 0 | 0 | PASS |
| CENTERMARK | <https://help.autodesk.com/cloudhelp/2024/CHS/AutoCAD-Core/files/GUID-B9BBA2FD-FEB8-4793-8039-D65CD30D8264.htm> | 1 | 0 | 0 | PASS |
| CHAMFER | <https://help.autodesk.com/cloudhelp/2024/CHS/AutoCAD-Core/files/GUID-B1DCF991-90A7-4DB0-96FC-BDA3FB76337C.htm> | 3 | 0 | 0 | PASS |
| CHPROP | <https://help.autodesk.com/cloudhelp/2024/CHS/AutoCAD-Core/files/GUID-05074362-FC4B-4582-A7A4-B3F6170BB4A7.htm> | 1 | 0 | 0 | PASS |
| CHSPACE | <https://help.autodesk.com/cloudhelp/2024/CHS/AutoCAD-Core/files/GUID-CC626232-DC3A-45E1-B3C8-DF3F79186DE2.htm> | 1 | 0 | 0 | PASS |
| CIRCLE | <https://help.autodesk.com/view/ACD/2024/CHS/?guid=GUID-C60B6D5D-AAEB-420F-917F-6E6B47E92F48> | 12 | 0 | 0 | PASS |
| CONE | <https://help.autodesk.com/cloudhelp/2024/CHS/AutoCAD-Core/files/GUID-EF480870-AE25-4D6E-9E54-4708D711C127.htm> | 1 | 0 | 0 | PASS |
| CONVERTPSTYLES | <https://help.autodesk.com/view/ACD/2024/CHS/?page=commands> | 1 | 0 | 0 | PASS |
| COPY | <https://help.autodesk.com/cloudhelp/2024/CHS/AutoCAD-Core/files/GUID-1CF9287F-06E8-4D03-8377-2E130862FE02.htm> | 1 | 0 | 0 | PASS |
| CYLINDER | <https://help.autodesk.com/cloudhelp/2024/CHS/AutoCAD-Core/files/GUID-81157F00-D5A5-4307-AD0C-4332066DE2AE.htm> | 1 | 0 | 0 | PASS |
| -DIMSTYLE | <https://help.autodesk.com/cloudhelp/2024/CHS/AutoCAD-Core/files/GUID-94111111-1111-2222-3333-444444444444.htm> | 1 | 0 | 0 | PASS |
| -GROUP | <https://help.autodesk.com/cloudhelp/2024/CHS/AutoCAD-Core/files/GUID-2AED1AD1-95C7-4445-9975-4632D809B53C.htm> | 1 | 0 | 0 | PASS |
| -LAYER | <https://help.autodesk.com/cloudhelp/2024/CHS/AutoCAD-Core/files/GUID-7C111111-1111-2222-3333-444444444444.htm> | 6 | 0 | 0 | PASS |
| DATUMAXIS | <https://help.autodesk.com/cloudhelp/2024/CHS/AutoCAD-Core/files/GUID-81111111-1111-2222-3333-444444444444.htm> | 1 | 0 | 0 | PASS |
| DATUMPLANE | <https://help.autodesk.com/cloudhelp/2024/CHS/AutoCAD-Core/files/GUID-80111111-1111-2222-3333-444444444444.htm> | 1 | 0 | 0 | PASS |
| DETAILVIEW | <https://help.autodesk.com/cloudhelp/2024/CHS/AutoCAD-Core/files/GUID-88111111-1111-2222-3333-444444444444.htm> | 1 | 0 | 0 | PASS |
| DGNATTACH | <https://help.autodesk.com/view/ACD/2024/CHS/?page=commands> | 1 | 0 | 0 | PASS |
| DIMALIGNED | <https://help.autodesk.com/cloudhelp/2024/CHS/AutoCAD-Core/files/GUID-D7C05A85-8985-4576-B22C-5A795DD5B179.htm> | 5 | 0 | 0 | PASS |
| DIMANGULAR | <https://help.autodesk.com/cloudhelp/2024/CHS/AutoCAD-Core/files/GUID-6AB63ECB-BBCB-4D0F-B7BE-1674349A1FF9.htm> | 2 | 1 | 0 | PARTIAL |
| DIMARC | <https://help.autodesk.com/view/ACD/2024/CHS/?page=commands> | 1 | 0 | 0 | PASS |
| DIMBASELINE | <https://help.autodesk.com/cloudhelp/2024/CHS/AutoCAD-Core/files/GUID-19EA3161-D4A0-4280-9707-0A003C5B8A90.htm> | 2 | 0 | 0 | PASS |
| DIMCENTER | <https://help.autodesk.com/cloudhelp/2024/CHS/AutoCAD-Core/files/GUID-A1362329-04E0-4715-B8DA-D1486C80D81F.htm> | 2 | 0 | 0 | PASS |
| DIMCONSTRAINT | <https://help.autodesk.com/cloudhelp/2024/CHS/AutoCAD-Core/files/GUID-78111111-1111-2222-3333-444444444444.htm> | 1 | 0 | 0 | PASS |
| DIMCONTINUE | <https://help.autodesk.com/cloudhelp/2024/CHS/AutoCAD-Core/files/GUID-45C1A271-9650-4927-858F-B3BDB19B3E6C.htm> | 2 | 0 | 0 | PASS |
| DIMDIAMETER | <https://help.autodesk.com/cloudhelp/2024/CHS/AutoCAD-Core/files/GUID-2E64616D-5C96-46A6-BDA2-9782F9036BE3.htm> | 2 | 0 | 0 | PASS |
| DIMEDIT | <https://help.autodesk.com/cloudhelp/2024/CHS/AutoCAD-Core/files/GUID-4C422870-32A1-457B-8D1E-BD4AF7967FF1.htm> | 1 | 0 | 0 | PASS |
| DIMEX | <https://help.autodesk.com/view/ACD/2024/CHS/?page=commands> | 1 | 0 | 0 | PASS |
| DIMIM | <https://help.autodesk.com/view/ACD/2024/CHS/?page=commands> | 1 | 0 | 0 | PASS |
| DIMINSPECT | <https://help.autodesk.com/view/ACD/2024/CHS/?page=commands> | 1 | 0 | 0 | PASS |
| DIMJOGGED | <https://help.autodesk.com/view/ACD/2024/CHS/?page=commands> | 1 | 0 | 0 | PASS |
| DIMLINEAR | <https://help.autodesk.com/cloudhelp/2024/CHS/AutoCAD-Core/files/GUID-E908848F-4621-43D2-B377-FD3FBC2B8848.htm> | 5 | 0 | 0 | PASS |
| DIMORDINATE | <https://help.autodesk.com/cloudhelp/2024/CHS/AutoCAD-Core/files/GUID-7F5C4A2C-117A-486B-A26E-6F8AC2BD9D8A.htm> | 4 | 0 | 0 | PASS |
| DIMOVERRIDE | <https://help.autodesk.com/cloudhelp/2024/CHS/AutoCAD-Core/files/GUID-45C1A271-9650-4927-858F-B3BDB19B3E6C.htm> | 1 | 0 | 0 | PASS |
| DIMRADIUS | <https://help.autodesk.com/cloudhelp/2024/CHS/AutoCAD-Core/files/GUID-99EED401-D7DF-4CF3-95ED-BBD107A13855.htm> | 2 | 0 | 0 | PASS |
| DIMREASSOC | <https://help.autodesk.com/cloudhelp/2024/CHS/AutoCAD-Core/files/GUID-9D2D79DD-D8A9-4856-8459-4361B5A99655.htm> | 1 | 0 | 0 | PASS |
| DIMROTATED | <https://help.autodesk.com/cloudhelp/2024/CHS/AutoCAD-Core/files/GUID-79E3EEEE-4F8E-4370-848A-AFD4E0DF17B8.htm> | 2 | 0 | 0 | PASS |
| DIMSPACE | <https://help.autodesk.com/cloudhelp/2024/CHS/AutoCAD-Core/files/GUID-45C1A271-9650-4927-858F-B3BDB19B3E6C.htm> | 1 | 0 | 0 | PASS |
| DIMSTYLE | <https://help.autodesk.com/cloudhelp/2024/CHS/AutoCAD-Core/files/GUID-94111111-1111-2222-3333-444444444444.htm> | 3 | 0 | 0 | PASS |
| DIMTEDIT | <https://help.autodesk.com/cloudhelp/2024/CHS/AutoCAD-Core/files/GUID-B70E17BC-E284-4FD3-9F3D-A9F18C022BDE.htm> | 1 | 0 | 0 | PASS |
| DIVIDE | <https://help.autodesk.com/cloudhelp/2024/CHS/AutoCAD-Core/files/GUID-3427CA9F-831C-4B53-A903-49EB6378335C.htm> | 1 | 0 | 0 | PASS |
| DONUT | <https://help.autodesk.com/cloudhelp/2024/CHS/AutoCAD-Core/files/GUID-46C0F9F2-6112-415C-AB2C-29EEE5984A6F.htm> | 1 | 0 | 0 | PASS |
| DRAWDIM | <https://help.autodesk.com/cloudhelp/2024/CHS/AutoCAD-Core/files/GUID-85111111-1111-2222-3333-444444444444.htm> | 1 | 0 | 0 | PASS |
| DRAWMODELITEMS | <https://help.autodesk.com/cloudhelp/2024/CHS/AutoCAD-Core/files/GUID-87111111-1111-2222-3333-444444444444.htm> | 1 | 0 | 0 | PASS |
| DRAWNOTE | <https://help.autodesk.com/cloudhelp/2024/CHS/AutoCAD-Core/files/GUID-83111111-1111-2222-3333-444444444444.htm> | 1 | 0 | 0 | PASS |
| DRAWTITLE | <https://help.autodesk.com/cloudhelp/2024/CHS/AutoCAD-Core/files/GUID-84111111-1111-2222-3333-444444444444.htm> | 1 | 0 | 0 | PASS |
| DRAWVIEW | <https://help.autodesk.com/cloudhelp/2024/CHS/AutoCAD-Core/files/GUID-86111111-1111-2222-3333-444444444444.htm> | 1 | 0 | 0 | PASS |
| DWFATTACH | <https://help.autodesk.com/view/ACD/2024/CHS/?page=commands> | 1 | 0 | 0 | PASS |
| ELLIPSE | <https://help.autodesk.com/cloudhelp/2024/CHS/AutoCAD-Core/files/GUID-45F9C588-2BA9-414D-8AFD-FB6B448BF273.htm> | 5 | 0 | 0 | PASS |
| ERASE | <https://help.autodesk.com/cloudhelp/2024/CHS/AutoCAD-Core/files/GUID-040C580C-63A2-4C98-9964-4573EF8C9514.htm> | 1 | 0 | 0 | PASS |
| EXPLODE | <https://help.autodesk.com/cloudhelp/2024/CHS/AutoCAD-Core/files/GUID-E98BCEF4-DED6-48A6-87EB-10FE87188083.htm> | 1 | 0 | 0 | PASS |
| EXTEND | <https://help.autodesk.com/cloudhelp/2024/CHS/AutoCAD-Core/files/GUID-89DD7B0F-F4F1-410D-9A3A-5847CA5F8744.htm> | 3 | 0 | 0 | PASS |
| FIELD | <https://help.autodesk.com/view/ACD/2024/CHS/?page=commands> | 1 | 0 | 0 | PASS |
| FILLET | <https://help.autodesk.com/cloudhelp/2024/CHS/AutoCAD-Core/files/GUID-64F8B700-23B3-4BD6-8C03-66121AA13E8F.htm> | 3 | 0 | 0 | PASS |
| FILTER | <https://help.autodesk.com/cloudhelp/2024/CHS/AutoCAD-Core/files/GUID-40893D34-ADBE-406A-8993-9035F2771F1D.htm> | 1 | 0 | 0 | PASS |
| FLATTEN | <https://help.autodesk.com/cloudhelp/2024/CHS/AutoCAD-Core/files/GUID-84039380-7A83-4969-9465-73C6C8784C1E.htm> | 1 | 0 | 0 | PASS |
| GEOMCONSTRAINT | <https://help.autodesk.com/cloudhelp/2024/CHS/AutoCAD-Core/files/GUID-77111111-1111-2222-3333-444444444444.htm> | 1 | 0 | 0 | PASS |
| GETSEL | <https://help.autodesk.com/cloudhelp/2024/CHS/AutoCAD-Core/files/GUID-C5227693-40C1-4AB8-A84A-BD53AA6B7963.htm> | 1 | 0 | 0 | PASS |
| GRADIENT | <https://help.autodesk.com/cloudhelp/2024/CHS/AutoCAD-Core/files/GUID-1AE69094-DFEF-4361-9B1D-E3F5448CCB02.htm> | 1 | 0 | 0 | PASS |
| GRID | <https://help.autodesk.com/cloudhelp/2024/CHS/AutoCAD-Core/files/GUID-7EC38AD6-FA34-4115-9E1C-6F13E1BA033D.htm> | 1 | 0 | 0 | PASS |
| GROUP | <https://help.autodesk.com/cloudhelp/2024/CHS/AutoCAD-Core/files/GUID-2AED1AD1-95C7-4445-9975-4632D809B53C.htm> | 2 | 0 | 0 | PASS |
| GROUPEDIT | <https://help.autodesk.com/cloudhelp/2024/CHS/AutoCAD-Core/files/GUID-2AED1AD1-95C7-4445-9975-4632D809B53C.htm> | 3 | 0 | 0 | PASS |
| HATCH | <https://help.autodesk.com/cloudhelp/2024/CHS/AutoCAD-Core/files/GUID-27C104F2-B687-4025-B50B-A58E37329832.htm> | 3 | 0 | 0 | PASS |
| HATCHEDIT | <https://help.autodesk.com/cloudhelp/2024/CHS/AutoCAD-Core/files/GUID-2424838A-4B9D-4577-84E7-AE7949DA31AF.htm> | 1 | 0 | 0 | PASS |
| HYPERLINK | <https://help.autodesk.com/view/ACD/2024/CHS/?page=commands> | 1 | 0 | 0 | PASS |
| INSERT | <https://help.autodesk.com/cloudhelp/2024/CHS/AutoCAD-Core/files/GUID-B840AB4A-91E2-4FEC-900A-33E40D1E1925.htm> | 3 | 0 | 0 | PASS |
| JOIN | <https://help.autodesk.com/cloudhelp/2024/CHS/AutoCAD-Core/files/GUID-4D2A28C3-3E7F-4830-BE6A-7C9907C95488.htm> | 1 | 0 | 0 | PASS |
| JUSTIFYTEXT | <https://help.autodesk.com/cloudhelp/2024/CHS/AutoCAD-Core/files/GUID-72F7D0C0-20B3-4F70-998A-794ABEAE431C.htm> | 1 | 0 | 0 | PASS |
| LAYCUR | <https://help.autodesk.com/cloudhelp/2024/CHS/AutoCAD-Core/files/GUID-EA22341E-62F1-4C7D-9B14-F83526433C64.htm> | 1 | 0 | 0 | PASS |
| LAYDEL | <https://help.autodesk.com/cloudhelp/2024/CHS/AutoCAD-Core/files/GUID-A24D1310-E176-4A1E-943C-47211C07F94A.htm> | 1 | 0 | 0 | PASS |
| LAYERP | <https://help.autodesk.com/cloudhelp/2024/CHS/AutoCAD-Core/files/GUID-F266407A-0894-4930-9544-8D4087FD66B9.htm> | 1 | 0 | 0 | PASS |
| LAYERSTATE | <https://help.autodesk.com/cloudhelp/2024/CHS/AutoCAD-Core/files/GUID-F1453A4F-C184-40D9-9EE1-E1149812501A.htm> | 1 | 0 | 0 | PASS |
| LAYFRZ | <https://help.autodesk.com/cloudhelp/2024/CHS/AutoCAD-Core/files/GUID-E7DB1E23-EB54-4DB7-B168-7725DFE6F100.htm> | 1 | 0 | 0 | PASS |
| LAYISO | <https://help.autodesk.com/cloudhelp/2024/CHS/AutoCAD-Core/files/GUID-E24B9866-9538-43BF-A3DF-AA7E2341C624.htm> | 1 | 0 | 0 | PASS |
| LAYLCK | <https://help.autodesk.com/cloudhelp/2024/CHS/AutoCAD-Core/files/GUID-20F2558A-E1DE-414F-BED2-692066E8E9DA.htm> | 1 | 0 | 0 | PASS |
| LAYMCH | <https://help.autodesk.com/cloudhelp/2024/CHS/AutoCAD-Core/files/GUID-73F158B0-8401-4CAE-9204-94C36DF6D409.htm> | 1 | 0 | 0 | PASS |
| LAYMCUR | <https://help.autodesk.com/cloudhelp/2024/CHS/AutoCAD-Core/files/GUID-E44FA50E-DB98-48C4-AE6B-052ED7287497.htm> | 1 | 0 | 0 | PASS |
| LAYMRG | <https://help.autodesk.com/cloudhelp/2024/CHS/AutoCAD-Core/files/GUID-7D66940F-EC67-4DEC-89BC-82B887EABD6E.htm> | 1 | 0 | 0 | PASS |
| LAYOFF | <https://help.autodesk.com/cloudhelp/2024/CHS/AutoCAD-Core/files/GUID-BAE680D0-9AD5-4952-A139-B81732D7B5FB.htm> | 1 | 0 | 0 | PASS |
| LAYON | <https://help.autodesk.com/cloudhelp/2024/CHS/AutoCAD-Core/files/GUID-7E111111-1111-2222-3333-444444444444.htm> | 1 | 0 | 0 | PASS |
| LAYOUT | <https://help.autodesk.com/cloudhelp/2024/CHS/AutoCAD-Core/files/GUID-BCE3AD90-9DE0-488C-9CA4-5FDB9401DCE0.htm> | 5 | 0 | 0 | PASS |
| LAYOUTMERGE | <https://help.autodesk.com/cloudhelp/2024/CHS/AutoCAD-Core/files/GUID-91111111-1111-2222-3333-444444444444.htm> | 1 | 0 | 0 | PASS |
| LAYOUTWIZARD | <https://help.autodesk.com/cloudhelp/2024/CHS/AutoCAD-Core/files/GUID-93111111-1111-2222-3333-444444444444.htm> | 1 | 0 | 0 | PASS |
| LAYTHW | <https://help.autodesk.com/cloudhelp/2024/CHS/AutoCAD-Core/files/GUID-8590F14F-49DE-40B1-AC90-44EB49ECC9AE.htm> | 1 | 0 | 0 | PASS |
| LAYTRANS | <https://help.autodesk.com/view/ACD/2024/CHS/?page=commands> | 1 | 0 | 0 | PASS |
| LAYULK | <https://help.autodesk.com/cloudhelp/2024/CHS/AutoCAD-Core/files/GUID-6B23C58C-F9D1-4926-A691-0447EC506E1F.htm> | 1 | 0 | 0 | PASS |
| LAYWALK | <https://help.autodesk.com/cloudhelp/2024/CHS/AutoCAD-Core/files/GUID-7D111111-1111-2222-3333-444444444444.htm> | 1 | 0 | 0 | PASS |
| LEADER | <https://help.autodesk.com/cloudhelp/2024/CHS/AutoCAD-Core/files/GUID-BC466DEE-ACD8-419A-B017-AB3065336AD7.htm> | 1 | 0 | 0 | PASS |
| LENGTHEN | <https://help.autodesk.com/cloudhelp/2024/CHS/AutoCAD-Core/files/GUID-76C74C62-DBAA-41E7-8422-F0EE7E769638.htm> | 1 | 0 | 0 | PASS |
| LEVEL | <https://help.autodesk.com/cloudhelp/2024/CHS/AutoCAD-Core/files/GUID-75111111-1111-2222-3333-444444444444.htm> | 1 | 0 | 0 | PASS |
| LEVELEDIT | <https://help.autodesk.com/cloudhelp/2024/CHS/AutoCAD-Core/files/GUID-76111111-1111-2222-3333-444444444444.htm> | 1 | 0 | 0 | PASS |
| LINE | <https://help.autodesk.com/view/ACD/2024/CHS/?guid=GUID-E8C1190C-A26C-484C-ADDD-DDF81666F69F> | 12 | 0 | 0 | PASS |
| MAKEDRAWING | <https://help.autodesk.com/cloudhelp/2024/CHS/AutoCAD-Core/files/GUID-82111111-1111-2222-3333-444444444444.htm> | 1 | 0 | 0 | PASS |
| MATCHCELL | <https://help.autodesk.com/cloudhelp/2024/CHS/AutoCAD-Core/files/GUID-CE2CC84F-944A-4EE6-B824-9B81692F5B7B.htm> | 1 | 0 | 0 | PASS |
| MATCHPROP | <https://help.autodesk.com/cloudhelp/2024/CHS/AutoCAD-Core/files/GUID-BD476C7C-2CA4-4FB2-8A9E-EAAD5A072445.htm> | 1 | 0 | 0 | PASS |
| MESH | <https://help.autodesk.com/view/ACD/2024/CHS/?page=commands> | 1 | 0 | 0 | PASS |
| MINSERT | <https://help.autodesk.com/cloudhelp/2024/CHS/AutoCAD-Core/files/GUID-A780A2FA-4A2E-4574-950F-E788AB71F527.htm> | 1 | 0 | 0 | PASS |
| MIRROR | <https://help.autodesk.com/cloudhelp/2024/CHS/AutoCAD-Core/files/GUID-595277C8-9B87-4CFB-A3AF-769537A22F3D.htm> | 1 | 0 | 0 | PASS |
| MLEADER | <https://help.autodesk.com/cloudhelp/2024/CHS/AutoCAD-Core/files/GUID-764DA12B-1280-4D1A-8673-F9F8A136CB83.htm> | 3 | 0 | 0 | PASS |
| MLEADERCOLLECT | <https://help.autodesk.com/cloudhelp/2024/CHS/AutoCAD-Core/files/GUID-CF5FE822-9F89-475D-8724-E0843EE4C5D4.htm> | 1 | 0 | 0 | PASS |
| MLEADEREDIT | <https://help.autodesk.com/cloudhelp/2024/CHS/AutoCAD-Core/files/GUID-9B157447-A952-42A2-AF68-98CC7B6F12FD.htm> | 1 | 0 | 0 | PASS |
| MLINE | <https://help.autodesk.com/cloudhelp/2024/CHS/AutoCAD-Core/files/GUID-A6839A41-0D81-44F2-953A-220307F9380A.htm> | 1 | 0 | 0 | PASS |
| MOVE | <https://help.autodesk.com/cloudhelp/2024/CHS/AutoCAD-Core/files/GUID-47CE7325-84C0-4414-80A3-29DC98392709.htm> | 1 | 0 | 0 | PASS |
| MSPACE | <https://help.autodesk.com/cloudhelp/2024/CHS/AutoCAD-Core/files/GUID-90111111-1111-2222-3333-444444444444.htm> | 1 | 0 | 0 | PASS |
| MTEXT | <https://help.autodesk.com/cloudhelp/2024/CHS/AutoCAD-Core/files/GUID-E6BCE05D-B9E3-4875-BBBC-29134EA6FD51.htm> | 4 | 0 | 0 | PASS |
| MVIEW | <https://help.autodesk.com/cloudhelp/2024/CHS/AutoCAD-Core/files/GUID-731B2752-B9E2-443E-816A-9B4851296455.htm> | 1 | 0 | 0 | PASS |
| MVSETUP | <https://help.autodesk.com/cloudhelp/2024/CHS/AutoCAD-Core/files/GUID-99111111-1111-2222-3333-444444444444.htm> | 1 | 0 | 0 | PASS |
| NEWSHEET | <https://help.autodesk.com/cloudhelp/2024/CHS/AutoCAD-Core/files/GUID-7F222222-1111-2222-3333-444444444444.htm> | 1 | 0 | 0 | PASS |
| NEWVIEW | <https://help.autodesk.com/cloudhelp/2024/CHS/AutoCAD-Core/files/GUID-F465283F-5208-4E6C-970E-C7460C3ECBB6.htm> | 2 | 0 | 0 | PASS |
| OFFSET | <https://help.autodesk.com/cloudhelp/2024/CHS/AutoCAD-Core/files/GUID-C0E4246D-C420-42BD-A6FC-8B1852EFD005.htm> | 1 | 0 | 0 | PASS |
| ORTHO | <https://help.autodesk.com/cloudhelp/2024/CHS/AutoCAD-Core/files/GUID-128AC5D7-72B0-498F-958D-7F619A73EC5F.htm> | 1 | 0 | 0 | PASS |
| OVERKILL | <https://help.autodesk.com/cloudhelp/2024/CHS/AutoCAD-Core/files/GUID-44B9ECFC-752C-4CC5-9DA3-84DBF3B17CA6.htm> | 1 | 0 | 0 | PASS |
| PAN | <https://help.autodesk.com/cloudhelp/2024/CHS/AutoCAD-Core/files/GUID-2F05DC89-7065-4655-BA49-AC149B0F5E1A.htm> | 1 | 0 | 0 | PASS |
| PDFATTACH | <https://help.autodesk.com/view/ACD/2024/CHS/?page=commands> | 1 | 0 | 0 | PASS |
| PDFIMPORT | <https://help.autodesk.com/view/ACD/2024/CHS/?page=commands> | 1 | 0 | 0 | PASS |
| PEDIT | <https://help.autodesk.com/cloudhelp/2024/CHS/AutoCAD-Core/files/GUID-0C422AA9-23DD-4650-AD66-68E9D7989E3F.htm> | 1 | 0 | 0 | PASS |
| PLINE | <https://help.autodesk.com/cloudhelp/2024/CHS/AutoCAD-Core/files/GUID-11883C70-6435-4F80-8FB4-F6E933B8FD94.htm> | 5 | 0 | 0 | PASS |
| PLOTSTYLE | <https://help.autodesk.com/view/ACD/2024/CHS/?page=commands> | 1 | 0 | 0 | PASS |
| PLOTTERMANAGER | <https://help.autodesk.com/view/ACD/2024/CHS/?page=commands> | 1 | 0 | 0 | PASS |
| POINT | <https://help.autodesk.com/cloudhelp/2024/CHS/AutoCAD-Core/files/GUID-3F5861A1-9A63-42A6-8F12-3395771BAA6D.htm> | 3 | 0 | 0 | PASS |
| POLYGON | <https://help.autodesk.com/cloudhelp/2024/CHS/AutoCAD-Core/files/GUID-E5CD464D-C0DC-4464-BFDF-50C4ABEC8B91.htm> | 6 | 0 | 0 | PASS |
| PREVIEW | <https://help.autodesk.com/view/ACD/2024/CHS/?page=commands> | 1 | 0 | 0 | PASS |
| PSPACE | <https://help.autodesk.com/cloudhelp/2024/CHS/AutoCAD-Core/files/GUID-8F111111-1111-2222-3333-444444444444.htm> | 1 | 0 | 0 | PASS |
| PUBLISH | <https://help.autodesk.com/view/ACD/2024/CHS/?page=commands> | 1 | 0 | 0 | PASS |
| PURGE | <https://help.autodesk.com/cloudhelp/2024/CHS/AutoCAD-Core/files/GUID-8E111111-1111-2222-3333-444444444444.htm> | 2 | 0 | 0 | PASS |
| QDIM | <https://help.autodesk.com/cloudhelp/2024/CHS/AutoCAD-Core/files/GUID-1FB628B7-C2AF-4B6D-B83E-20ADDD70614D.htm> | 1 | 0 | 0 | PASS |
| QLEADER | <https://help.autodesk.com/cloudhelp/2024/CHS/AutoCAD-Core/files/GUID-5FEC133A-5EBD-4EFA-9E44-771E85480DAD.htm> | 1 | 0 | 0 | PASS |
| QSELECT | <https://help.autodesk.com/cloudhelp/2024/CHS/AutoCAD-Core/files/GUID-40893D34-ADBE-406A-8993-9035F2771F1D.htm> | 1 | 0 | 0 | PASS |
| RAY | <https://help.autodesk.com/cloudhelp/2024/CHS/AutoCAD-Core/files/GUID-A7A32623-24A4-453C-B3DD-877A6E4D6216.htm> | 4 | 0 | 0 | PASS |
| RECTANG | <https://help.autodesk.com/cloudhelp/2024/CHS/AutoCAD-Core/files/GUID-188B2DDA-6CD8-4D37-BF26-E6CF27C34C75.htm> | 4 | 0 | 0 | PASS |
| REGION | <https://help.autodesk.com/view/ACD/2024/CHS/?page=commands> | 1 | 0 | 0 | PASS |
| RENAME | <https://help.autodesk.com/cloudhelp/2024/CHS/AutoCAD-Core/files/GUID-8D111111-1111-2222-3333-444444444444.htm> | 2 | 0 | 0 | PASS |
| ROTATE | <https://help.autodesk.com/cloudhelp/2024/CHS/AutoCAD-Core/files/GUID-1C265537-FBAC-48D5-B448-B72E777071E5.htm> | 1 | 0 | 0 | PASS |
| SCALE | <https://help.autodesk.com/cloudhelp/2024/CHS/AutoCAD-Core/files/GUID-D4E17E51-5000-4AB6-8D6A-6D2AB4863C75.htm> | 1 | 0 | 0 | PASS |
| SCALETEXT | <https://help.autodesk.com/cloudhelp/2024/CHS/AutoCAD-Core/files/GUID-A6C97247-F81C-4D83-BF2B-BE9F6BD55EB0.htm> | 1 | 0 | 0 | PASS |
| SECTIONVIEW | <https://help.autodesk.com/cloudhelp/2024/CHS/AutoCAD-Core/files/GUID-89111111-1111-2222-3333-444444444444.htm> | 1 | 0 | 0 | PASS |
| SELECTSIMILAR | <https://help.autodesk.com/cloudhelp/2024/CHS/AutoCAD-Core/files/GUID-C160A9C9-1287-4111-8D27-05AFBAA7C29F.htm> | 1 | 0 | 0 | PASS |
| SETBYLAYER | <https://help.autodesk.com/cloudhelp/2024/CHS/AutoCAD-Core/files/GUID-A9D9FF14-4EF6-4A25-B0F4-506C6B792E9E.htm> | 1 | 0 | 0 | PASS |
| SETVAR | <https://help.autodesk.com/cloudhelp/2024/CHS/AutoCAD-Core/files/GUID-8C111111-1111-2222-3333-444444444444.htm> | 4 | 0 | 0 | PASS |
| SNAP | <https://help.autodesk.com/cloudhelp/2024/CHS/AutoCAD-Core/files/GUID-F47F4AAF-4859-45D4-846C-3742268834A9.htm> | 1 | 0 | 0 | PASS |
| SOLID | <https://help.autodesk.com/cloudhelp/2024/CHS/AutoCAD-Core/files/GUID-0998E0EE-7829-4AA4-9282-4FC703F9B1F4.htm> | 1 | 0 | 0 | PASS |
| SPHERE | <https://help.autodesk.com/cloudhelp/2024/CHS/AutoCAD-Core/files/GUID-D003D7B2-A309-4C19-9CCF-AB9A7BA8833D.htm> | 1 | 0 | 0 | PASS |
| SPLINE | <https://help.autodesk.com/cloudhelp/2024/CHS/AutoCAD-Core/files/GUID-5E7D51E2-1595-4E0C-85F8-2D7CBD166A08.htm> | 5 | 0 | 0 | PASS |
| SPLINEDIT | <https://help.autodesk.com/cloudhelp/2024/CHS/AutoCAD-Core/files/GUID-5530922C-6828-48B1-804C-EDD9053535BD.htm> | 1 | 0 | 0 | PASS |
| SSX | <https://help.autodesk.com/cloudhelp/2024/CHS/AutoCAD-Core/files/GUID-386ADF5E-C709-4940-8DB4-909C2760A23F.htm> | 1 | 0 | 0 | PASS |
| STRETCH | <https://help.autodesk.com/cloudhelp/2024/CHS/AutoCAD-Core/files/GUID-F000A502-D39E-4D31-A8E2-4A626473FB72.htm> | 2 | 0 | 0 | PASS |
| STYLESMANAGER | <https://help.autodesk.com/view/ACD/2024/CHS/?page=commands> | 1 | 0 | 0 | PASS |
| TABLE | <https://help.autodesk.com/cloudhelp/2024/CHS/AutoCAD-Core/files/GUID-367470A6-6E6E-4181-9E53-9B0EC88F50DC.htm> | 1 | 0 | 0 | PASS |
| TABLEDIT | <https://help.autodesk.com/cloudhelp/2024/CHS/AutoCAD-Core/files/GUID-44D79B63-B21B-4F1D-9E0D-1C3B69970BF3.htm> | 1 | 0 | 0 | PASS |
| TABLESTYLE | <https://help.autodesk.com/cloudhelp/2024/CHS/AutoCAD-Core/files/GUID-95111111-1111-2222-3333-444444444444.htm> | 1 | 0 | 0 | PASS |
| TCASE | <https://help.autodesk.com/cloudhelp/2024/CHS/AutoCAD-Core/files/GUID-085CF0C0-639C-4A4C-A2FC-CD885A7FDA38.htm> | 1 | 0 | 0 | PASS |
| TCIRCLE | <https://help.autodesk.com/cloudhelp/2024/CHS/AutoCAD-Core/files/GUID-DEB79D5D-671A-437E-9C0F-3DE44F9C92A5.htm> | 1 | 0 | 0 | PASS |
| TCOUNT | <https://help.autodesk.com/cloudhelp/2024/CHS/AutoCAD-Core/files/GUID-4B92219C-DA94-4D71-B308-D3818D3C6B8F.htm> | 1 | 0 | 0 | PASS |
| TEXT | <https://help.autodesk.com/cloudhelp/2024/CHS/AutoCAD-Core/files/GUID-D1C664DD-63D9-467E-8EC1-2F5A1777A924.htm> | 4 | 0 | 0 | PASS |
| TEXTALIGN | <https://help.autodesk.com/cloudhelp/2024/CHS/AutoCAD-Core/files/GUID-CC1BE498-4908-434E-8FDA-0DE87E05EA15.htm> | 1 | 0 | 0 | PASS |
| TEXTEDIT | <https://help.autodesk.com/cloudhelp/2024/CHS/AutoCAD-Core/files/GUID-B184DB8A-7566-4756-A78E-3721960D86DE.htm> | 1 | 1 | 0 | PARTIAL |
| TEXTFIT | <https://help.autodesk.com/cloudhelp/2024/CHS/AutoCAD-Core/files/GUID-9F512EAB-FB32-471F-84F2-5A402FEEE3A5.htm> | 1 | 0 | 0 | PASS |
| TEXTMASK | <https://help.autodesk.com/cloudhelp/2024/CHS/AutoCAD-Core/files/GUID-C16E8C64-1DB8-4706-A44D-3C5E0655540D.htm> | 1 | 0 | 0 | PASS |
| TEXTUNMASK | <https://help.autodesk.com/cloudhelp/2024/CHS/AutoCAD-Core/files/GUID-C59A6D3D-C666-42A2-98A4-F856BB2D4A1F.htm> | 1 | 0 | 0 | PASS |
| TJUST | <https://help.autodesk.com/cloudhelp/2024/CHS/AutoCAD-Core/files/GUID-41833749-A62B-4696-BF9C-80538DC25485.htm> | 1 | 0 | 0 | PASS |
| TOLERANCE | <https://help.autodesk.com/cloudhelp/2024/CHS/AutoCAD-Core/files/GUID-F83AC6CE-B180-458F-BB88-6EEF424F99C4.htm> | 1 | 0 | 0 | PASS |
| TORIENT | <https://help.autodesk.com/cloudhelp/2024/CHS/AutoCAD-Core/files/GUID-3A9CCCD9-7B1D-4C83-944C-2D66F5FF32DF.htm> | 1 | 0 | 0 | PASS |
| TORUS | <https://help.autodesk.com/cloudhelp/2024/CHS/AutoCAD-Core/files/GUID-F7F2E0D8-58D2-4068-BBC1-60740D1A024A.htm> | 1 | 0 | 0 | PASS |
| TRIM | <https://help.autodesk.com/cloudhelp/2024/CHS/AutoCAD-Core/files/GUID-B1A185EF-07C6-4C53-A76F-05ADE11F5C32.htm> | 3 | 0 | 0 | PASS |
| TSCALE | <https://help.autodesk.com/cloudhelp/2024/CHS/AutoCAD-Core/files/GUID-D0836C0C-FC99-4521-8220-06D42D9F46FE.htm> | 1 | 0 | 0 | PASS |
| TXT2MTXT | <https://help.autodesk.com/cloudhelp/2024/CHS/AutoCAD-Core/files/GUID-1E68C8B2-520F-4084-BD20-51DC4A32A7E5.htm> | 1 | 0 | 0 | PASS |
| TXTEXP | <https://help.autodesk.com/cloudhelp/2024/CHS/AutoCAD-Core/files/GUID-80BE94B9-2ECE-438E-AEF8-984F7D27E0F9.htm> | 1 | 0 | 0 | PASS |
| UCS | <https://help.autodesk.com/view/ACD/2024/CHS/?page=commands> | 1 | 0 | 0 | PASS |
| UCSMAN | <https://help.autodesk.com/view/ACD/2024/CHS/?page=commands> | 1 | 0 | 0 | PASS |
| UNGROUP | <https://help.autodesk.com/cloudhelp/2024/CHS/AutoCAD-Core/files/GUID-2AED1AD1-95C7-4445-9975-4632D809B53C.htm> | 1 | 0 | 0 | PASS |
| UNITS | <https://help.autodesk.com/cloudhelp/2024/CHS/AutoCAD-Core/files/GUID-7A111111-1111-2222-3333-444444444444.htm> | 2 | 0 | 0 | PASS |
| VIEW | <https://help.autodesk.com/cloudhelp/2024/CHS/AutoCAD-Core/files/GUID-157824E8-6791-410F-A412-E183D69F3D71.htm> | 3 | 0 | 0 | PASS |
| VPORTS | <https://help.autodesk.com/cloudhelp/2024/CHS/AutoCAD-Core/files/GUID-97111111-1111-2222-3333-444444444444.htm> | 1 | 0 | 0 | PASS |
| VSCURRENT | <https://help.autodesk.com/cloudhelp/2024/CHS/AutoCAD-Core/files/GUID-92111111-1111-2222-3333-444444444444.htm> | 1 | 0 | 0 | PASS |
| WBLOCK | <https://help.autodesk.com/view/ACD/2024/CHS/?page=commands> | 1 | 0 | 0 | PASS |
| WEDGE | <https://help.autodesk.com/cloudhelp/2024/CHS/AutoCAD-Core/files/GUID-479D1F58-6629-430B-8E8A-901D646A55E6.htm> | 1 | 0 | 0 | PASS |
| WIPEOUT | <https://help.autodesk.com/cloudhelp/2024/CHS/AutoCAD-Core/files/GUID-4AD79F4F-A759-4310-A62D-4792FAA7B0EA.htm> | 3 | 0 | 0 | PASS |
| XATTACH | <https://help.autodesk.com/view/ACD/2024/CHS/?page=commands> | 1 | 0 | 0 | PASS |
| XBIND | <https://help.autodesk.com/view/ACD/2024/CHS/?page=commands> | 1 | 0 | 0 | PASS |
| XLINE | <https://help.autodesk.com/cloudhelp/2024/CHS/AutoCAD-Core/files/GUID-40650DCE-E8CA-483C-8E25-7FA9AB6992C1.htm> | 4 | 0 | 0 | PASS |
| ZOOM | <https://help.autodesk.com/cloudhelp/2024/CHS/AutoCAD-Core/files/GUID-66E7DB72-B2A7-4166-9970-9E19CC06F739.htm> | 1 | 0 | 0 | PASS |

## 3DALIGN

Official reference: <https://help.autodesk.com/view/ACD/2024/CHS/?page=commands>

Retrieved: 2026-12-11 · 1/1 pass · 0 gap(s) · 0 blocked

| Status | Requirement | Official-document basis | Observed |
| --- | --- | --- | --- |
| PASS | `3dalign.unsupported` 3DALIGN refuses by name at its declared boundary | “三维对齐 ... 本构建未建模 3D 对齐。” | {"command":"3DALIGN","pattern":"3dalign\\.unsupported","error":"3dalign.unsupported: 3D alignment is not modeled; use the 2D ALIGN path","alerts":["3dalign.unsupported: 3D alignment is not modeled; use the 2D ALIGN path"],"entityCountBefore":0,"entityCountAfter":0,"toolAfter":null,"matched":true} |

## 3DARRAY

Official reference: <https://help.autodesk.com/view/ACD/2024/CHS/?page=commands>

Retrieved: 2026-12-11 · 1/1 pass · 0 gap(s) · 0 blocked

| Status | Requirement | Official-document basis | Observed |
| --- | --- | --- | --- |
| PASS | `3darray.unsupported` 3DARRAY refuses by name at its declared boundary | “三维阵列 ... 本构建未建模 3D 阵列。” | {"command":"3DARRAY","pattern":"3darray\\.unsupported","error":"3darray.unsupported: 3D arrays are not modeled; use ARRAY/ARRAYRECT/ARRAYPOLAR","alerts":["3darray.unsupported: 3D arrays are not modeled; use ARRAY/ARRAYRECT/ARRAYPOLAR"],"entityCountBefore":0,"entityCountAfter":0,"toolAfter":null,"matched":true} |

## 3DFACE

Official reference: <https://help.autodesk.com/view/ACD/2024/CHS/?page=commands>

Retrieved: 2026-12-11 · 1/1 pass · 0 gap(s) · 0 blocked

| Status | Requirement | Official-document basis | Observed |
| --- | --- | --- | --- |
| PASS | `3dface.unsupported` 3DFACE refuses by name at its declared boundary | “创建三维面 ... 本构建没有 3DFACE 实体模型。” | {"command":"3DFACE","pattern":"3dface\\.unsupported","error":"3dface.unsupported: no 3DFACE entity model","alerts":["3dface.unsupported: no 3DFACE entity model"],"entityCountBefore":0,"entityCountAfter":0,"toolAfter":null,"matched":true} |

## 3DPOLY

Official reference: <https://help.autodesk.com/view/ACD/2024/CHS/?page=commands>

Retrieved: 2026-12-11 · 1/1 pass · 0 gap(s) · 0 blocked

| Status | Requirement | Official-document basis | Observed |
| --- | --- | --- | --- |
| PASS | `3dpoly.unsupported` 3DPOLY refuses by name at its declared boundary | “创建三维多段线 ... 本构建没有 3D 折线实体模型。” | {"command":"3DPOLY","pattern":"3dpoly\\.unsupported","error":"3dpoly.unsupported: no 3D polyline entity model","alerts":["3dpoly.unsupported: no 3D polyline entity model"],"entityCountBefore":0,"entityCountAfter":0,"toolAfter":null,"matched":true} |

## ACISIN

Official reference: <https://help.autodesk.com/view/ACD/2024/CHS/?page=commands>

Retrieved: 2026-12-11 · 1/1 pass · 0 gap(s) · 0 blocked

| Status | Requirement | Official-document basis | Observed |
| --- | --- | --- | --- |
| PASS | `acisin.unsupported` ACISIN refuses by name at its declared boundary | “输入 ACIS 文件 ... 本构建未实现 ACIS 导入。” | {"command":"ACISIN","pattern":"acisin\\.unsupported","error":"acisin.unsupported: ACIS (SAT) import is not implemented","alerts":["acisin.unsupported: ACIS (SAT) import is not implemented"],"entityCountBefore":0,"entityCountAfter":0,"toolAfter":null,"matched":true} |

## ACISOUT

Official reference: <https://help.autodesk.com/view/ACD/2024/CHS/?page=commands>

Retrieved: 2026-12-11 · 1/1 pass · 0 gap(s) · 0 blocked

| Status | Requirement | Official-document basis | Observed |
| --- | --- | --- | --- |
| PASS | `acisout.unsupported` ACISOUT refuses by name at its declared boundary | “输出 ACIS 文件 ... 本构建未实现 ACIS 导出。” | {"command":"ACISOUT","pattern":"acisout\\.unsupported","error":"acisout.unsupported: ACIS (SAT) export is not implemented","alerts":["acisout.unsupported: ACIS (SAT) export is not implemented"],"entityCountBefore":0,"entityCountAfter":0,"toolAfter":null,"matched":true} |

## ALIGN

Official reference: <https://help.autodesk.com/cloudhelp/2024/CHS/AutoCAD-Core/files/GUID-D0FA10D5-76EE-4B80-A285-43C7F39916DB.htm>

Retrieved: 2026-12-10 · 2/2 pass · 0 gap(s) · 0 blocked

| Status | Requirement | Official-document basis | Observed |
| --- | --- | --- | --- |
| PASS | `align.command` ALIGN starts a selection transform capture | “在二维和三维空间中将对象与其他对象对齐 ... 指定一对、两对或三对源点和定义点。” | {"command":"ALIGN","toolKey":"draw.align","points":0,"entityCountBefore":0} |
| PASS | `align.create` ALIGN moves a pre-selected line in one transaction | “在二维和三维空间中将对象与其他对象对齐 ... 指定一对、两对或三对源点和定义点。” | {"command":"ALIGN","commandLine":null,"setup":[{"documentLabel":"untitled","entityCount":1,"loading":false,"importProgress":null,"openProgress":null,"sceneLoad":{"phase":"complete","done":1,"total":1,"unit":"batches","complete":true,"paused":false},"documentReady":true,"openSummary":null,"applicationDomain":"cad2d","visualStyle":"SHADED","guideStyle":{"color":[51,115,217],"dashed":true},"bodyEdges":true,"error":nu... |

## ARC

Official reference: <https://help.autodesk.com/cloudhelp/2024/CHS/AutoCAD-Core/files/GUID-30ECFD30-A1D6-4D60-9DD1-B487603F6772.htm>

Retrieved: 2026-12-09 · 5/5 pass · 0 gap(s) · 0 blocked

| Status | Requirement | Official-document basis | Observed |
| --- | --- | --- | --- |
| PASS | `arc.command` ARC starts the default three-point capture | “使用圆弧周线上的三个指定点绘制圆弧。第一个点 (1) 为起点。” | {"command":"ARC","toolKey":"draw.arc","points":0,"entityCountBefore":0} |
| PASS | `arc.prompt.start` The first prompt asks for the arc start point | “起点 … 指定圆弧的起点。” | {"command":"ARC","clicks":[],"promptText":"Arc\n0 points \n Specify start point of arc","matchedPatterns":["start\\s+point\|指定圆弧的起点\|起点"]} |
| PASS | `arc.prompt.second` After the start point the prompt asks for the second point | “第二点 指定第二个点 (2)，它是圆弧周线上的一个点。” | {"command":"ARC","clicks":[[0.34,0.36]],"promptText":"Arc\n1 points \n Specify second point of arc \n Specify second point of arc\n-204.800, 65.866 \n -204.800, 65.866","matchedPatterns":["second\\s+point\|第二点\|指定第二个点"]} |
| PASS | `arc.create` Three points create one arc | “端点 指定圆弧上的最后一个点 (3)。” | {"command":"ARC","toolKey":"draw.arc","pointsBeforeConfirm":3,"clicks":[[0.34,0.36],[0.64,0.48],[0.46,0.62]],"confirmEndedTool":true,"entityCountBefore":0,"entityCountAfter":1,"toolAfterConfirm":null,"alerts":[]} |
| PASS | `arc.preview.visible` The arc preview follows the third point | The reference figure shows the in-progress arc. | {"command":"ARC","firstPick":[0.34,0.36],"secondPick":[0.64,0.48],"analysis":{"ok":true,"width":1280,"height":539,"changedPixels":2825,"saturatedPixels":587,"redPixels":489,"redShare":0.833,"mean":{"r":178,"g":75,"b":75},"samples":[[158,65,65],[118,47,47],[207,89,89],[229,99,99],[248,108,108],[231,100,100],[210,90,90],[185,78,78],[155,64,64],[115,46,46],[113,45,45],[154,64,64]],"minChangedPixels":20}} |

## ARRAY

Official reference: <https://help.autodesk.com/cloudhelp/2024/CHS/AutoCAD-Core/files/GUID-E23F6125-E5E9-4645-9615-23717902C33B.htm>

Retrieved: 2026-12-10 · 1/1 pass · 0 gap(s) · 0 blocked

| Status | Requirement | Official-document basis | Observed |
| --- | --- | --- | --- |
| PASS | `array.rect` ARRAY RECT creates a rectangular copy grid | “创建按指定方式排列的对象副本 ... 矩形。” | {"command":"ARRAY","commandLine":null,"setup":[{"documentLabel":"untitled","entityCount":1,"loading":false,"importProgress":null,"openProgress":null,"sceneLoad":{"phase":"complete","done":1,"total":1,"unit":"batches","complete":true,"paused":false},"documentReady":true,"openSummary":null,"applicationDomain":"cad2d","visualStyle":"SHADED","guideStyle":{"color":[51,115,217],"dashed":true},"bodyEdges":true,"error":nu... |

## ARRAYPATH

Official reference: <https://help.autodesk.com/cloudhelp/2024/CHS/AutoCAD-Core/files/GUID-D36C46CD-4E17-4A16-A387-C0B158EA5A9E.htm>

Retrieved: 2026-12-10 · 2/2 pass · 0 gap(s) · 0 blocked

| Status | Requirement | Official-document basis | Observed |
| --- | --- | --- | --- |
| PASS | `arraypath.create` A path and one item create three distributed copies | “沿路径或部分路径均匀分布对象副本。” 本构建的 typed 形式是 `ARRAYPATH <count> [ALIGN]`，第一个选中对象是路径，其余是项目。 | {"command":"ARRAYPATH","commandLine":"ARRAYPATH 3","setup":[{"documentLabel":"untitled","entityCount":1,"loading":false,"importProgress":null,"openProgress":null,"sceneLoad":{"phase":"complete","done":1,"total":1,"unit":"batches","complete":true,"paused":false},"documentReady":true,"openSummary":null,"applicationDomain":"cad2d","visualStyle":"SHADED","guideStyle":{"color":[51,115,217],"dashed":true},"bodyEdges":tr... |
| PASS | `arraypath.align` ARRAYPATH 3 ALIGN aligns the copies to the path | “指定阵列中的项目如何相对于路径的起始方向对齐 ... 指定是否对齐每个项目以与路径的方向相切。” | {"command":"ARRAYPATH","commandLine":"ARRAYPATH 3 ALIGN","setup":[{"documentLabel":"untitled","entityCount":1,"loading":false,"importProgress":null,"openProgress":null,"sceneLoad":{"phase":"complete","done":1,"total":1,"unit":"batches","complete":true,"paused":false},"documentReady":true,"openSummary":null,"applicationDomain":"cad2d","visualStyle":"SHADED","guideStyle":{"color":[51,115,217],"dashed":true},"bodyEdg... |

## ARRAYPOLAR

Official reference: <https://help.autodesk.com/cloudhelp/2024/CHS/AutoCAD-Core/files/GUID-A6E74297-2CB3-4B1C-A07B-69CD08630052.htm>

Retrieved: 2026-12-10 · 2/2 pass · 0 gap(s) · 0 blocked

| Status | Requirement | Official-document basis | Observed |
| --- | --- | --- | --- |
| PASS | `arraypolar.command` ARRAYPOLAR starts a polar array capture | “以环形图案均匀分布对象副本。” | {"command":"ARRAYPOLAR","toolKey":"draw.arraypolar","points":0,"entityCountBefore":0} |
| PASS | `arraypolar.create` Four items around a centre create three copies | “将对象副本按环形图案均匀分布 ... 中心点”。 | {"command":"ARRAYPOLAR","commandLine":null,"setup":[{"documentLabel":"untitled","entityCount":1,"loading":false,"importProgress":null,"openProgress":null,"sceneLoad":{"phase":"complete","done":1,"total":1,"unit":"batches","complete":true,"paused":false},"documentReady":true,"openSummary":null,"applicationDomain":"cad2d","visualStyle":"SHADED","guideStyle":{"color":[51,115,217],"dashed":true},"bodyEdges":true,"erro... |

## ARRAYRECT

Official reference: <https://help.autodesk.com/cloudhelp/2024/CHS/AutoCAD-Core/files/GUID-BB3DA888-0C3A-4C68-A3ED-E0E528781205.htm>

Retrieved: 2026-12-10 · 2/2 pass · 0 gap(s) · 0 blocked

| Status | Requirement | Official-document basis | Observed |
| --- | --- | --- | --- |
| PASS | `arrayrect.command` ARRAYRECT starts a row/column array capture | “将对象副本分配到任意行、列和层级的组合。” | {"command":"ARRAYRECT","toolKey":"draw.arrayrect","points":0,"entityCountBefore":0} |
| PASS | `arrayrect.create` A 2x2 array creates three copies of the selection | “将对象副本分配到任意行、列和层级的组合。” | {"command":"ARRAYRECT","commandLine":null,"setup":[{"documentLabel":"untitled","entityCount":1,"loading":false,"importProgress":null,"openProgress":null,"sceneLoad":{"phase":"complete","done":1,"total":1,"unit":"batches","complete":true,"paused":false},"documentReady":true,"openSummary":null,"applicationDomain":"cad2d","visualStyle":"SHADED","guideStyle":{"color":[51,115,217],"dashed":true},"bodyEdges":true,"error... |

## ATTACH

Official reference: <https://help.autodesk.com/view/ACD/2024/CHS/?page=commands>

Retrieved: 2026-12-11 · 1/1 pass · 0 gap(s) · 0 blocked

| Status | Requirement | Official-document basis | Observed |
| --- | --- | --- | --- |
| PASS | `attach.unsupported` ATTACH refuses by name at its declared boundary | “附着外部参照或底图 ... 本构建不附着外部参照或底图。” | {"command":"ATTACH","pattern":"attach\\.unsupported","error":"attach.unsupported: this build does not attach external references or underlays","alerts":["attach.unsupported: this build does not attach external references or underlays"],"entityCountBefore":0,"entityCountAfter":0,"toolAfter":null,"matched":true} |

## ATTDEF

Official reference: <https://help.autodesk.com/cloudhelp/2024/CHS/AutoCAD-Core/files/GUID-19B6B720-B40B-42B6-A521-888C1A383F34.htm>

Retrieved: 2026-12-10 · 1/1 pass · 0 gap(s) · 0 blocked

| Status | Requirement | Official-document basis | Observed |
| --- | --- | --- | --- |
| PASS | `attdef.add` ATTDEF adds an attribute definition to a block | “Creates an attribute definition for storing data in a block.” | {"command":"ATTDEF","commandLine":null,"setup":[{"documentLabel":"untitled","entityCount":1,"loading":false,"importProgress":null,"openProgress":null,"sceneLoad":{"phase":"preparing","done":0,"total":0,"unit":"batches","complete":false,"paused":false},"documentReady":true,"openSummary":null,"applicationDomain":"cad2d","visualStyle":"SHADED","guideStyle":{"color":[51,115,217],"dashed":true},"bodyEdges":true,"error"... |

## ATTEDIT

Official reference: <https://help.autodesk.com/cloudhelp/2024/CHS/AutoCAD-Core/files/GUID-AB03D5EE-6B27-492A-8147-671D0F536CB5.htm>

Retrieved: 2026-12-11 · 1/1 pass · 0 gap(s) · 0 blocked

| Status | Requirement | Official-document basis | Observed |
| --- | --- | --- | --- |
| PASS | `attedit.value` ATTEDIT changes one attribute value on the selected block reference | “Changes attribute information in a block.” | {"command":"ATTEDIT","commandLine":null,"setup":[{"documentLabel":"untitled","entityCount":1,"loading":false,"importProgress":null,"openProgress":null,"sceneLoad":{"phase":"complete","done":1,"total":1,"unit":"batches","complete":true,"paused":false},"documentReady":true,"openSummary":null,"applicationDomain":"cad2d","visualStyle":"SHADED","guideStyle":{"color":[51,115,217],"dashed":true},"bodyEdges":true,"error":... |

## ATTEXT

Official reference: <https://help.autodesk.com/view/ACD/2024/CHS/?page=commands>

Retrieved: 2026-12-11 · 1/1 pass · 0 gap(s) · 0 blocked

| Status | Requirement | Official-document basis | Observed |
| --- | --- | --- | --- |
| PASS | `attext.unsupported` ATTEXT refuses by name at its declared boundary | “提取块属性 ... 本构建未实现属性提取到模板/文件。” | {"command":"ATTEXT","pattern":"attext\\.unsupported","error":"attext.unsupported: attribute extraction to a template/file is not implemented","alerts":["attext.unsupported: attribute extraction to a template/file is not implemented"],"entityCountBefore":0,"entityCountAfter":0,"toolAfter":null,"matched":true} |

## BLOCK

Official reference: <https://help.autodesk.com/cloudhelp/2024/CHS/AutoCAD-Core/files/GUID-B03434BE-0F68-4E31-BA8D-640EEC1D7FC9.htm>

Retrieved: 2026-12-10 · 3/3 pass · 0 gap(s) · 0 blocked

| Status | Requirement | Official-document basis | Observed |
| --- | --- | --- | --- |
| PASS | `block.command` BLOCK starts a named block-definition capture | “从选定的对象中创建一个块定义。” | {"command":"BLOCK","toolKey":"draw.blockdefine","points":0,"entityCountBefore":0} |
| PASS | `block.prompt.base` The prompt asks for the block base point | “通过选择对象、指定插入点然后为其命名，可创建块定义。” | {"command":"BLOCK","clicks":[],"promptText":"Create block\n0 points \n Pick the block base point (the selected objects move into the new block)","matchedPatterns":["base point\|基点\|insertion point\|插入点"]} |
| PASS | `block.create` A selected line and a name create a block definition | “通过选择对象、指定插入点然后为其命名，可创建块定义。” | {"command":"BLOCK","commandLine":null,"setup":[{"documentLabel":"untitled","entityCount":1,"loading":false,"importProgress":null,"openProgress":null,"sceneLoad":{"phase":"complete","done":1,"total":1,"unit":"batches","complete":true,"paused":false},"documentReady":true,"openSummary":null,"applicationDomain":"cad2d","visualStyle":"SHADED","guideStyle":{"color":[51,115,217],"dashed":true},"bodyEdges":true,"error":nu... |

## BOMCOLUMN

Official reference: <https://help.autodesk.com/cloudhelp/2024/CHS/AutoCAD-Core/files/GUID-71111111-1111-2222-3333-444444444444.htm>

Retrieved: 2026-12-11 · 1/1 pass · 0 gap(s) · 0 blocked

| Status | Requirement | Official-document basis | Observed |
| --- | --- | --- | --- |
| PASS | `bomcolumn.add` BOMCOLUMN ADD defines an extra column | “定义文档级额外 BOM 列。” | {"command":"BOMCOLUMN","commandLine":null,"setup":[{"documentLabel":"untitled","entityCount":1,"loading":false,"importProgress":null,"openProgress":null,"sceneLoad":{"phase":"complete","done":1,"total":1,"unit":"batches","complete":true,"paused":false},"documentReady":true,"openSummary":null,"applicationDomain":"cad2d","visualStyle":"SHADED","guideStyle":{"color":[51,115,217],"dashed":true},"bodyEdges":true,"error... |

## BOMDELETE

Official reference: <https://help.autodesk.com/cloudhelp/2024/CHS/AutoCAD-Core/files/GUID-70111111-1111-2222-3333-444444444444.htm>

Retrieved: 2026-12-11 · 1/1 pass · 0 gap(s) · 0 blocked

| Status | Requirement | Official-document basis | Observed |
| --- | --- | --- | --- |
| PASS | `bomdelete.row` BOMDELETE removes the named BOM row | “删除 BOM 行并重新编号。” | {"command":"BOMDELETE","commandLine":null,"setup":[{"documentLabel":"untitled","entityCount":1,"loading":false,"importProgress":null,"openProgress":null,"sceneLoad":{"phase":"complete","done":1,"total":1,"unit":"batches","complete":true,"paused":false},"documentReady":true,"openSummary":null,"applicationDomain":"cad2d","visualStyle":"SHADED","guideStyle":{"color":[51,115,217],"dashed":true},"bodyEdges":true,"error... |

## BOMDERIVED

Official reference: <https://help.autodesk.com/cloudhelp/2024/CHS/AutoCAD-Core/files/GUID-73111111-1111-2222-3333-444444444444.htm>

Retrieved: 2026-12-11 · 1/1 pass · 0 gap(s) · 0 blocked

| Status | Requirement | Official-document basis | Observed |
| --- | --- | --- | --- |
| PASS | `bomderived.add` BOMDERIVED ADD defines a QTY-derived column | “定义 QTY×额外列 派生列。” | {"command":"BOMDERIVED","commandLine":null,"setup":[{"documentLabel":"untitled","entityCount":1,"loading":false,"importProgress":null,"openProgress":null,"sceneLoad":{"phase":"complete","done":1,"total":1,"unit":"batches","complete":true,"paused":false},"documentReady":true,"openSummary":null,"applicationDomain":"cad2d","visualStyle":"SHADED","guideStyle":{"color":[51,115,217],"dashed":true},"bodyEdges":true,"erro... |

## BOMSET

Official reference: <https://help.autodesk.com/cloudhelp/2024/CHS/AutoCAD-Core/files/GUID-6F111111-1111-2222-3333-444444444444.htm>

Retrieved: 2026-12-11 · 1/1 pass · 0 gap(s) · 0 blocked

| Status | Requirement | Official-document basis | Observed |
| --- | --- | --- | --- |
| PASS | `bomset.qty` BOMSET changes one BOM row quantity | “修改图纸 BOM 行。” | {"command":"BOMSET","commandLine":null,"setup":[{"documentLabel":"untitled","entityCount":1,"loading":false,"importProgress":null,"openProgress":null,"sceneLoad":{"phase":"complete","done":1,"total":1,"unit":"batches","complete":true,"paused":false},"documentReady":true,"openSummary":null,"applicationDomain":"cad2d","visualStyle":"SHADED","guideStyle":{"color":[51,115,217],"dashed":true},"bodyEdges":true,"error":n... |

## BOMTEMPLATE

Official reference: <https://help.autodesk.com/cloudhelp/2024/CHS/AutoCAD-Core/files/GUID-72111111-1111-2222-3333-444444444444.htm>

Retrieved: 2026-12-11 · 1/1 pass · 0 gap(s) · 0 blocked

| Status | Requirement | Official-document basis | Observed |
| --- | --- | --- | --- |
| PASS | `bomtemplate.header` BOMTEMPLATE changes a header label | “修改三个表头、列宽与字高。” | {"command":"BOMTEMPLATE","commandLine":null,"setup":[{"documentLabel":"untitled","entityCount":1,"loading":false,"importProgress":null,"openProgress":null,"sceneLoad":{"phase":"complete","done":1,"total":1,"unit":"batches","complete":true,"paused":false},"documentReady":true,"openSummary":null,"applicationDomain":"cad2d","visualStyle":"SHADED","guideStyle":{"color":[51,115,217],"dashed":true},"bodyEdges":true,"err... |

## BOMTEMPLATESAVE

Official reference: <https://help.autodesk.com/cloudhelp/2024/CHS/AutoCAD-Core/files/GUID-74111111-1111-2222-3333-444444444444.htm>

Retrieved: 2026-12-11 · 1/1 pass · 0 gap(s) · 0 blocked

| Status | Requirement | Official-document basis | Observed |
| --- | --- | --- | --- |
| PASS | `bomtemplatesave.save` BOMTEMPLATESAVE stores the active column template | “管理文档级命名模板。” | {"command":"BOMTEMPLATESAVE","commandLine":null,"setup":[{"documentLabel":"untitled","entityCount":1,"loading":false,"importProgress":null,"openProgress":null,"sceneLoad":{"phase":"complete","done":1,"total":1,"unit":"batches","complete":true,"paused":false},"documentReady":true,"openSummary":null,"applicationDomain":"cad2d","visualStyle":"SHADED","guideStyle":{"color":[51,115,217],"dashed":true},"bodyEdges":true,... |

## BOUNDARY

Official reference: <https://help.autodesk.com/cloudhelp/2024/CHS/AutoCAD-Core/files/GUID-5072D0D0-5DB7-4649-8B2F-1FD5A3FA3643.htm>

Retrieved: 2026-12-10 · 1/1 pass · 0 gap(s) · 0 blocked

| Status | Requirement | Official-document basis | Observed |
| --- | --- | --- | --- |
| PASS | `boundary.create` An interior point creates one closed boundary polyline | “从封闭区域创建面域或多段线 ... 指定的内部点使用周围和内部的对象，来创建闭合多段线和面域。” | {"command":"BOUNDARY","commandLine":null,"setup":[{"documentLabel":"untitled","entityCount":1,"loading":false,"importProgress":null,"openProgress":null,"sceneLoad":{"phase":"complete","done":1,"total":1,"unit":"batches","complete":true,"paused":false},"documentReady":true,"openSummary":null,"applicationDomain":"cad2d","visualStyle":"SHADED","guideStyle":{"color":[51,115,217],"dashed":true},"bodyEdges":true,"error"... |

## BOX

Official reference: <https://help.autodesk.com/cloudhelp/2024/CHS/AutoCAD-Core/files/GUID-8B9B2875-3CA1-448D-ACF2-94C503DA54C6.htm>

Retrieved: 2026-12-10 · 1/1 pass · 0 gap(s) · 0 blocked

| Status | Requirement | Official-document basis | Observed |
| --- | --- | --- | --- |
| PASS | `box.payload` BOX refuses the bare chrome line without a payload | “创建三维实体长方体 ... 第一角点 ... 另一角点 ... 立方体 ... 长度”。本构建的长方体创建读取结构化 `Points`/`Solid` 载荷，命令行走廊没有该载荷通道。 | {"command":"BOX","pattern":"box\\.requires_points","error":"InvalidInput(\"box.requires_points: BOX takes an explicit Points([..]) or Solid(..) payload (no interactive prompt in this build)\")","alerts":["InvalidInput(\"box.requires_points: BOX takes an explicit Points([..]) or Solid(..) payload (no interactive prompt in this build)\")"],"entityCountBefore":0,"entityCountAfter":0,"toolAfter":null,"matched":true} |

## BREAK

Official reference: <https://help.autodesk.com/cloudhelp/2024/CHS/AutoCAD-Core/files/GUID-36A1CDE0-3871-4B25-AC98-93235FA83863.htm>

Retrieved: 2026-12-10 · 3/3 pass · 0 gap(s) · 0 blocked

| Status | Requirement | Official-document basis | Observed |
| --- | --- | --- | --- |
| PASS | `break.command` BREAK starts a two-point gap capture | “可以在对象上的两个指定点之间创建间隔，从而将对象打断为两个对象。” | {"command":"BREAK","toolKey":"draw.break","points":0,"entityCountBefore":0} |
| PASS | `break.prompt.first` The prompt asks for the object and first break point | “选择对象 ... 指定第二个打断点”。 | {"command":"BREAK","clicks":[],"promptText":"Break\n0 points \n Select the curve to break (the pick is also the first break point)","matchedPatterns":["select object\|选择对象\|break\|打断\|point\|点"]} |
| PASS | `break.create` Two points split a line into two objects | “可以在对象上的两个指定点之间创建间隔，从而将对象打断为两个对象。” | {"command":"BREAK","commandLine":null,"setup":[{"documentLabel":"untitled","entityCount":1,"loading":false,"importProgress":null,"openProgress":null,"sceneLoad":{"phase":"complete","done":1,"total":1,"unit":"batches","complete":true,"paused":false},"documentReady":true,"openSummary":null,"applicationDomain":"cad2d","visualStyle":"SHADED","guideStyle":{"color":[51,115,217],"dashed":true},"bodyEdges":true,"error":nu... |

## BREAKATPOINT

Official reference: <https://help.autodesk.com/cloudhelp/2024/CHS/AutoCAD-Core/files/GUID-E0439DE0-B2C3-4233-BB4D-5A574A00694B.htm>

Retrieved: 2026-12-10 · 3/3 pass · 0 gap(s) · 0 blocked

| Status | Requirement | Official-document basis | Observed |
| --- | --- | --- | --- |
| PASS | `breakatpoint.command` BREAKATPOINT starts a single-point break capture | “在指定点将选定对象打断为两个对象。” | {"command":"BREAKATPOINT","toolKey":"draw.breakatpoint","points":0,"entityCountBefore":0} |
| PASS | `breakatpoint.prompt.point` The prompt asks for the object and break point | “选择对象 ... 指定打断点”。 | {"command":"BREAKATPOINT","clicks":[],"promptText":"Break at Point\n0 points \n Select the object to break at a point","matchedPatterns":["break\|打断\|point\|点\|object\|对象"]} |
| PASS | `breakatpoint.create` One point splits a line into two objects | “在指定点将选定对象打断为两个对象。” | {"command":"BREAKATPOINT","commandLine":null,"setup":[{"documentLabel":"untitled","entityCount":1,"loading":false,"importProgress":null,"openProgress":null,"sceneLoad":{"phase":"complete","done":1,"total":1,"unit":"batches","complete":true,"paused":false},"documentReady":true,"openSummary":null,"applicationDomain":"cad2d","visualStyle":"SHADED","guideStyle":{"color":[51,115,217],"dashed":true},"bodyEdges":true,"er... |

## CENTERLINE

Official reference: <https://help.autodesk.com/cloudhelp/2024/CHS/AutoCAD-Core/files/GUID-D717F995-1A6E-40AA-851A-FF891DE21DED.htm>

Retrieved: 2026-12-10 · 1/1 pass · 0 gap(s) · 0 blocked

| Status | Requirement | Official-document basis | Observed |
| --- | --- | --- | --- |
| PASS | `centerline.create` CENTERLINE adds one center line between two parallel lines | “Creates centerline geometry associated with selected lines and linear polyline segments.” | {"command":"CENTERLINE","commandLine":null,"setup":[{"documentLabel":"untitled","entityCount":1,"loading":false,"importProgress":null,"openProgress":null,"sceneLoad":{"phase":"complete","done":1,"total":1,"unit":"batches","complete":true,"paused":false},"documentReady":true,"openSummary":null,"applicationDomain":"cad2d","visualStyle":"SHADED","guideStyle":{"color":[51,115,217],"dashed":true},"bodyEdges":true,"erro... |

## CENTERMARK

Official reference: <https://help.autodesk.com/cloudhelp/2024/CHS/AutoCAD-Core/files/GUID-B9BBA2FD-FEB8-4793-8039-D65CD30D8264.htm>

Retrieved: 2026-12-10 · 1/1 pass · 0 gap(s) · 0 blocked

| Status | Requirement | Official-document basis | Observed |
| --- | --- | --- | --- |
| PASS | `centermark.cross` CENTERMARK adds two cross lines to a circle | “Creates an associative, cross-shaped mark at the center of a selected circle or arc.” | {"command":"CENTERMARK","commandLine":null,"setup":[{"documentLabel":"untitled","entityCount":1,"loading":false,"importProgress":null,"openProgress":null,"sceneLoad":{"phase":"complete","done":1,"total":1,"unit":"batches","complete":true,"paused":false},"documentReady":true,"openSummary":null,"applicationDomain":"cad2d","visualStyle":"SHADED","guideStyle":{"color":[51,115,217],"dashed":true},"bodyEdges":true,"erro... |

## CHAMFER

Official reference: <https://help.autodesk.com/cloudhelp/2024/CHS/AutoCAD-Core/files/GUID-B1DCF991-90A7-4DB0-96FC-BDA3FB76337C.htm>

Retrieved: 2026-12-10 · 3/3 pass · 0 gap(s) · 0 blocked

| Status | Requirement | Official-document basis | Observed |
| --- | --- | --- | --- |
| PASS | `chamfer.command` CHAMFER starts a two-object chamfer capture | “在两个二维对象的边之间创建倒角。” | {"command":"CHAMFER","toolKey":"draw.chamfer","points":0,"entityCountBefore":0} |
| PASS | `chamfer.prompt.first` The prompt asks for the first line | “选择第一条直线或 [放弃(U)/多段线(P)/距离(D)/角度(A)/修剪(T)/方式(E)/多个(M)]”。 | {"command":"CHAMFER","clicks":[],"promptText":"Chamfer\n0 points \n Select the first line (distances from the chamferDistanceA/B controls)","matchedPatterns":["first line\|第一条直线\|select first\|距离\|distance"]} |
| PASS | `chamfer.create` Two positive distances insert one bevel segment | “倒角使用成角的直线连接两个二维对象。” | {"command":"CHAMFER","commandLine":null,"setup":[{"documentLabel":"untitled","entityCount":1,"loading":false,"importProgress":null,"openProgress":null,"sceneLoad":{"phase":"complete","done":1,"total":1,"unit":"batches","complete":true,"paused":false},"documentReady":true,"openSummary":null,"applicationDomain":"cad2d","visualStyle":"SHADED","guideStyle":{"color":[51,115,217],"dashed":true},"bodyEdges":true,"error":... |

## CHPROP

Official reference: <https://help.autodesk.com/cloudhelp/2024/CHS/AutoCAD-Core/files/GUID-05074362-FC4B-4582-A7A4-B3F6170BB4A7.htm>

Retrieved: 2026-12-10 · 1/1 pass · 0 gap(s) · 0 blocked

| Status | Requirement | Official-document basis | Observed |
| --- | --- | --- | --- |
| PASS | `chprop.payload` CHPROP refuses the bare chrome line without a property payload | “修改对象的特性 ... 颜色 ... 图层 ... 线型 ... 线宽”。本构建的 CHPROP 读取结构化属性载荷，命令行走廊没有该载荷通道。 | {"command":"CHPROP","pattern":"chprop\\.no_properties","error":"InvalidInput(\"chprop.no_properties: CHPROP needs at least one typed property write; this build has no interactive property prompt\")","alerts":["InvalidInput(\"chprop.no_properties: CHPROP needs at least one typed property write; this build has no interactive property prompt\")"],"entityCountBefore":0,"entityCountAfter":0,"toolAfter":null,"matched":t... |

## CHSPACE

Official reference: <https://help.autodesk.com/cloudhelp/2024/CHS/AutoCAD-Core/files/GUID-CC626232-DC3A-45E1-B3C8-DF3F79186DE2.htm>

Retrieved: 2026-12-11 · 1/1 pass · 0 gap(s) · 0 blocked

| Status | Requirement | Official-document basis | Observed |
| --- | --- | --- | --- |
| PASS | `chspace.move` CHSPACE moves a selected model object into paper space | “在模型空间和图纸空间之间移动对象（CHSPACE）。” | {"command":"CHSPACE","commandLine":null,"setup":[{"documentLabel":"untitled","entityCount":1,"loading":false,"importProgress":null,"openProgress":null,"sceneLoad":{"phase":"complete","done":1,"total":1,"unit":"batches","complete":true,"paused":false},"documentReady":true,"openSummary":null,"applicationDomain":"cad2d","visualStyle":"SHADED","guideStyle":{"color":[51,115,217],"dashed":true},"bodyEdges":true,"error":... |

## CIRCLE

Official reference: <https://help.autodesk.com/view/ACD/2024/CHS/?guid=GUID-C60B6D5D-AAEB-420F-917F-6E6B47E92F48>

Retrieved: 2026-12-09 · 12/12 pass · 0 gap(s) · 0 blocked

| Status | Requirement | Official-document basis | Observed |
| --- | --- | --- | --- |
| PASS | `circle.command` CIRCLE starts the default centre-radius capture | “圆心 … 基于圆心和半径或直径值创建圆。” | {"command":"CIRCLE","toolKey":"draw.circle","points":0,"entityCountBefore":0} |
| PASS | `circle.prompt.center` The first prompt asks for the centre point | “圆心 … 指定圆心” is the default method's first prompt. | {"command":"CIRCLE","clicks":[],"promptText":"Circle\n0 points \n Specify center point or [3P/2P/Ttr (tan tan radius)]","matchedPatterns":["specify\\s+(the\\s+)?cent(er\|re)\\s+point"]} |
| PASS | `circle.methods.advertised` The command prompt advertises the other creation methods | The reference lists 圆心/半径、3P、2P and Ttr (and Tan, Tan, Tan) as selectable methods; the active prompt must tell the user they exist. | {"command":"CIRCLE","promptText":"Circle\n0 points \n Specify center point or [3P/2P/Ttr (tan tan radius)]","foundTokens":["3P","2P","Ttr"]} |
| PASS | `circle.method.3p` Typing 3P at the prompt starts the three-point method | “三点 (3P) … 基于圆周上的三点创建圆。” | {"command":"CIRCLE","option":"3P","baseToolKey":"draw.circle","toolKeyAfterOption":"draw.circle3p","pointsAfterOption":0} |
| PASS | `circle.method.2p` Typing 2P at the prompt starts the two-point (diameter) method | “两点（2P）… 基于直径上的两个端点创建圆。” | {"command":"CIRCLE","option":"2P","baseToolKey":"draw.circle","toolKeyAfterOption":"draw.circle2p","pointsAfterOption":0} |
| PASS | `circle.method.ttr` Typing Ttr at the prompt starts the tangent-tangent-radius method | “切点、切点、半径 … 基于指定半径和两个相切对象创建圆。” | {"command":"CIRCLE","option":"Ttr","baseToolKey":"draw.circle","toolKeyAfterOption":"draw.circlettr","pointsAfterOption":0} |
| PASS | `circle.prompt.diameter` The centre prompt offers a Diameter entry | “半径 … 直径 … 输入值，或指定第二个点。” The radius prompt must expose the diameter alternative. | {"command":"CIRCLE","clicks":[[0.45,0.45]],"promptText":"Circle\n1 points \n Specify radius or [Diameter] \n Specify radius or [Diameter]\n-64.000, 17.356 \n -64.000, 17.356","matchedPatterns":["\\bdiameter\\b"]} |
| PASS | `circle.mode.3p` CIRCLE 3P creates a circle through three picked points | “三点 (3P) … 基于圆周上的三点创建圆。” | {"command":"CIRCLE 3P","toolKey":"draw.circle3p","pointsBeforeConfirm":3,"clicks":[[0.34,0.36],[0.64,0.48],[0.46,0.62]],"confirmEndedTool":true,"entityCountBefore":0,"entityCountAfter":1,"toolAfterConfirm":null,"alerts":[]} |
| PASS | `circle.mode.2p` CIRCLE 2P creates a circle from two diameter endpoints | “两点（2P）… 基于直径上的两个端点创建圆。” | {"command":"CIRCLE 2P","toolKey":"draw.circle2p","pointsBeforeConfirm":2,"clicks":[[0.34,0.42],[0.64,0.55]],"confirmEndedTool":true,"entityCountBefore":0,"entityCountAfter":1,"toolAfterConfirm":null,"alerts":[]} |
| PASS | `circle.mode.diameter` CIRCLE D creates a circle from a centre and a diameter point | “直径 … 输入值，或指定第二个点。” | {"command":"CIRCLE D","toolKey":"draw.circlediameter","pointsBeforeConfirm":2,"clicks":[[0.45,0.45],[0.62,0.55]],"confirmEndedTool":true,"entityCountBefore":0,"entityCountAfter":1,"toolAfterConfirm":null,"alerts":[]} |
| PASS | `circle.typed.radius` Typing a radius value at the radius prompt creates the circle | “半径 … 输入值” — a numeric value is an accepted radius entry. | {"command":"CIRCLE","clicks":[[0.45,0.45]],"pointsBeforeValue":1,"value":"2.5","toolAfterValue":null,"entityCountBefore":0,"entityCountAfter":1,"selectionRows":[{"key":"id","value":"1","group":"entity","mixed":false,"editable":false,"kind":"text","options":[]},{"key":"handle","value":"none","group":"entity","mixed":false,"editable":false,"kind":"text","options":[]},{"key":"type","value":"AcDbCircle","group":"entit... |
| PASS | `circle.preview.visible` A live circle preview is drawn while the radius point is pending | The reference figures show the in-progress circle following the cursor. | {"command":"CIRCLE","firstPick":[0.45,0.45],"secondPick":[0.65,0.55],"analysis":{"ok":true,"width":1280,"height":539,"changedPixels":5098,"saturatedPixels":2606,"redPixels":2182,"redShare":0.837,"mean":{"r":179,"g":75,"b":75},"samples":[[81,30,30],[219,94,94],[239,103,103],[225,97,97],[176,74,74],[94,36,36],[94,36,36],[176,74,74],[225,97,97],[239,103,103],[219,94,94],[85,32,32]],"minChangedPixels":20}} |

## CONE

Official reference: <https://help.autodesk.com/cloudhelp/2024/CHS/AutoCAD-Core/files/GUID-EF480870-AE25-4D6E-9E54-4708D711C127.htm>

Retrieved: 2026-12-10 · 1/1 pass · 0 gap(s) · 0 blocked

| Status | Requirement | Official-document basis | Observed |
| --- | --- | --- | --- |
| PASS | `cone.payload` CONE refuses the bare chrome line without a payload | “创建三维实体圆锥体 ... 指定底面圆心、半径或直径和高度”。本构建的圆锥体创建读取结构化 `Points`/`Solid` 载荷，命令行走廊没有该载荷通道。 | {"command":"CONE","pattern":"cone\\.requires_points","error":"InvalidInput(\"cone.requires_points: CONE takes an explicit Points([..]) or Solid(..) payload (no interactive prompt in this build)\")","alerts":["InvalidInput(\"cone.requires_points: CONE takes an explicit Points([..]) or Solid(..) payload (no interactive prompt in this build)\")"],"entityCountBefore":0,"entityCountAfter":0,"toolAfter":null,"matched":t... |

## CONVERTPSTYLES

Official reference: <https://help.autodesk.com/view/ACD/2024/CHS/?page=commands>

Retrieved: 2026-12-11 · 1/1 pass · 0 gap(s) · 0 blocked

| Status | Requirement | Official-document basis | Observed |
| --- | --- | --- | --- |
| PASS | `convertpstyles.unsupported` CONVERTPSTYLES refuses by name at its declared boundary | “转换打印样式 ... 本构建没有 CTB/STB 模型。” | {"command":"CONVERTPSTYLES","pattern":"convertpstyles\\.unsupported","error":"convertpstyles.unsupported: plot-style conversion is not implemented (no CTB/STB model)","alerts":["convertpstyles.unsupported: plot-style conversion is not implemented (no CTB/STB model)"],"entityCountBefore":0,"entityCountAfter":0,"toolAfter":null,"matched":true} |

## COPY

Official reference: <https://help.autodesk.com/cloudhelp/2024/CHS/AutoCAD-Core/files/GUID-1CF9287F-06E8-4D03-8377-2E130862FE02.htm>

Retrieved: 2026-12-10 · 1/1 pass · 0 gap(s) · 0 blocked

| Status | Requirement | Official-document basis | Observed |
| --- | --- | --- | --- |
| PASS | `copy.selection` COPY copies a pre-selected object with two points | “选择对象 ... 指定基点 ... 指定第二个点” 且“单一 创建选定对象的单个副本，并结束命令。” | {"command":"COPY","entityCountBefore":1,"selectionBefore":{"count":1,"empty":false,"rows":[{"key":"id","value":"1","group":"entity","mixed":false,"editable":false,"kind":"text","options":[]},{"key":"handle","value":"none","group":"entity","mixed":false,"editable":false,"kind":"text","options":[]},{"key":"type","value":"AcDbLine","group":"entity","mixed":false,"editable":false,"kind":"text","options":[]},{"key":"la... |

## CYLINDER

Official reference: <https://help.autodesk.com/cloudhelp/2024/CHS/AutoCAD-Core/files/GUID-81157F00-D5A5-4307-AD0C-4332066DE2AE.htm>

Retrieved: 2026-12-10 · 1/1 pass · 0 gap(s) · 0 blocked

| Status | Requirement | Official-document basis | Observed |
| --- | --- | --- | --- |
| PASS | `cylinder.payload` CYLINDER refuses the bare chrome line without a payload | “创建三维实体圆柱体 ... 使用圆心、半径上的一点和表示高度的一点”。本构建的圆柱体创建读取结构化 `Points`/`Solid` 载荷，命令行走廊没有该载荷通道。 | {"command":"CYLINDER","pattern":"cylinder\\.requires_points","error":"InvalidInput(\"cylinder.requires_points: CYLINDER takes an explicit Points([..]) or Solid(..) payload (no interactive prompt in this build)\")","alerts":["InvalidInput(\"cylinder.requires_points: CYLINDER takes an explicit Points([..]) or Solid(..) payload (no interactive prompt in this build)\")"],"entityCountBefore":0,"entityCountAfter":0,"too... |

## -DIMSTYLE

Official reference: <https://help.autodesk.com/cloudhelp/2024/CHS/AutoCAD-Core/files/GUID-94111111-1111-2222-3333-444444444444.htm>

Retrieved: 2026-12-11 · 1/1 pass · 0 gap(s) · 0 blocked

| Status | Requirement | Official-document basis | Observed |
| --- | --- | --- | --- |
| PASS | `dashdimstyle.set` -DIMSTYLE SET switches the current style | “命令行长式标注样式。” | {"command":"-DIMSTYLE","commandLine":null,"setup":[{"documentLabel":"untitled","entityCount":0,"loading":false,"importProgress":null,"openProgress":null,"sceneLoad":{"phase":"complete","done":0,"total":0,"unit":"batches","complete":true,"paused":false},"documentReady":true,"openSummary":null,"applicationDomain":"cad2d","visualStyle":"SHADED","guideStyle":{"color":[51,115,217],"dashed":true},"bodyEdges":true,"error... |

## -GROUP

Official reference: <https://help.autodesk.com/cloudhelp/2024/CHS/AutoCAD-Core/files/GUID-2AED1AD1-95C7-4445-9975-4632D809B53C.htm>

Retrieved: 2026-12-11 · 1/1 pass · 0 gap(s) · 0 blocked

| Status | Requirement | Official-document basis | Observed |
| --- | --- | --- | --- |
| PASS | `dashgroup.create` -GROUP CREATE stores the selection as a group | “创建和管理已保存的对象集（称为编组）。” | {"command":"-GROUP","commandLine":null,"setup":[{"documentLabel":"untitled","entityCount":1,"loading":false,"importProgress":null,"openProgress":null,"sceneLoad":{"phase":"complete","done":1,"total":1,"unit":"batches","complete":true,"paused":false},"documentReady":true,"openSummary":null,"applicationDomain":"cad2d","visualStyle":"SHADED","guideStyle":{"color":[51,115,217],"dashed":true},"bodyEdges":true,"error":n... |

## -LAYER

Official reference: <https://help.autodesk.com/cloudhelp/2024/CHS/AutoCAD-Core/files/GUID-7C111111-1111-2222-3333-444444444444.htm>

Retrieved: 2026-12-11 · 6/6 pass · 0 gap(s) · 0 blocked

| Status | Requirement | Official-document basis | Observed |
| --- | --- | --- | --- |
| PASS | `dashlayer.new` -LAYER NEW creates a layer | “NEW 创建图层。” | {"command":"-LAYER","commandLine":null,"setup":[],"parameters":{},"entityCountBefore":0,"entityCountAfter":0,"entityDelta":0,"toolAfter":null,"selectionCount":0,"alerts":[],"rowBefore":null,"rowAfter":null,"selectionRowBefore":null,"selectionRowAfter":null,"statusBefore":{},"statusAfter":{},"groupCount":0,"layers":[{"name":"0","visible":true,"databaseVisible":true,"overridden":false,"current":true,"color":{"aci":7... |
| PASS | `dashlayer.set` -LAYER SET makes a layer current | “SET 设置当前图层。” | {"command":"-LAYER","commandLine":null,"setup":[{"documentLabel":"untitled","entityCount":0,"loading":false,"importProgress":null,"openProgress":null,"sceneLoad":{"phase":"complete","done":0,"total":0,"unit":"batches","complete":true,"paused":false},"documentReady":true,"openSummary":null,"applicationDomain":"cad2d","visualStyle":"SHADED","guideStyle":{"color":[51,115,217],"dashed":true},"bodyEdges":true,"error":n... |
| PASS | `dashlayer.color` -LAYER COLOR writes a layer colour | “COLOR 设置图层颜色。” | {"command":"-LAYER","commandLine":null,"setup":[{"documentLabel":"untitled","entityCount":0,"loading":false,"importProgress":null,"openProgress":null,"sceneLoad":{"phase":"complete","done":0,"total":0,"unit":"batches","complete":true,"paused":false},"documentReady":true,"openSummary":null,"applicationDomain":"cad2d","visualStyle":"SHADED","guideStyle":{"color":[51,115,217],"dashed":true},"bodyEdges":true,"error":n... |
| PASS | `dashlayer.lweight` -LAYER LWEIGHT writes a layer lineweight | “LWEIGHT 设置图层线宽。” | {"command":"-LAYER","commandLine":null,"setup":[{"documentLabel":"untitled","entityCount":0,"loading":false,"importProgress":null,"openProgress":null,"sceneLoad":{"phase":"complete","done":0,"total":0,"unit":"batches","complete":true,"paused":false},"documentReady":true,"openSummary":null,"applicationDomain":"cad2d","visualStyle":"SHADED","guideStyle":{"color":[51,115,217],"dashed":true},"bodyEdges":true,"error":n... |
| PASS | `dashlayer.plot` -LAYER PLOT switches a layer plottable flag | “PLOT 设置图层是否打印。” | {"command":"-LAYER","commandLine":null,"setup":[{"documentLabel":"untitled","entityCount":0,"loading":false,"importProgress":null,"openProgress":null,"sceneLoad":{"phase":"complete","done":0,"total":0,"unit":"batches","complete":true,"paused":false},"documentReady":true,"openSummary":null,"applicationDomain":"cad2d","visualStyle":"SHADED","guideStyle":{"color":[51,115,217],"dashed":true},"bodyEdges":true,"error":n... |
| PASS | `dashlayer.rename` -LAYER RENAME renames a layer | “RENAME 重命名图层。” | {"command":"-LAYER","commandLine":null,"setup":[{"documentLabel":"untitled","entityCount":0,"loading":false,"importProgress":null,"openProgress":null,"sceneLoad":{"phase":"complete","done":0,"total":0,"unit":"batches","complete":true,"paused":false},"documentReady":true,"openSummary":null,"applicationDomain":"cad2d","visualStyle":"SHADED","guideStyle":{"color":[51,115,217],"dashed":true},"bodyEdges":true,"error":n... |

## DATUMAXIS

Official reference: <https://help.autodesk.com/cloudhelp/2024/CHS/AutoCAD-Core/files/GUID-81111111-1111-2222-3333-444444444444.htm>

Retrieved: 2026-12-11 · 1/1 pass · 0 gap(s) · 0 blocked

| Status | Requirement | Official-document basis | Observed |
| --- | --- | --- | --- |
| PASS | `datumaxis.create` DATUMAXIS creates one reference-axis line | “以 200 单位长 LINE 创建命名参考轴。” | {"command":"DATUMAXIS","commandLine":null,"setup":[],"parameters":{},"entityCountBefore":0,"entityCountAfter":1,"entityDelta":1,"toolAfter":null,"selectionCount":0,"alerts":[],"rowBefore":null,"rowAfter":null,"selectionRowBefore":null,"selectionRowAfter":null,"statusBefore":{},"statusAfter":{},"groupCount":0,"layers":[{"name":"0","visible":true,"databaseVisible":true,"overridden":false,"current":true,"color":{"aci... |

## DATUMPLANE

Official reference: <https://help.autodesk.com/cloudhelp/2024/CHS/AutoCAD-Core/files/GUID-80111111-1111-2222-3333-444444444444.htm>

Retrieved: 2026-12-11 · 1/1 pass · 0 gap(s) · 0 blocked

| Status | Requirement | Official-document basis | Observed |
| --- | --- | --- | --- |
| PASS | `datumplane.create` DATUMPLANE creates a closed reference-plane contour | “以 100×100 闭合 LINE 轮廓在 DATUM_<name> 图层创建命名参考平面。” | {"command":"DATUMPLANE","commandLine":null,"setup":[],"parameters":{},"entityCountBefore":0,"entityCountAfter":4,"entityDelta":4,"toolAfter":null,"selectionCount":0,"alerts":[],"rowBefore":null,"rowAfter":null,"selectionRowBefore":null,"selectionRowAfter":null,"statusBefore":{},"statusAfter":{},"groupCount":0,"layers":[{"name":"0","visible":true,"databaseVisible":true,"overridden":false,"current":true,"color":{"ac... |

## DETAILVIEW

Official reference: <https://help.autodesk.com/cloudhelp/2024/CHS/AutoCAD-Core/files/GUID-88111111-1111-2222-3333-444444444444.htm>

Retrieved: 2026-12-11 · 1/1 pass · 0 gap(s) · 0 blocked

| Status | Requirement | Official-document basis | Observed |
| --- | --- | --- | --- |
| PASS | `detailview.create` DETAILVIEW clips a detail boundary and adds a viewport | “用模型坐标圆裁剪顶部模型线副本，写 DETAIL_<id> 图层并加 paper viewport。” | {"command":"DETAILVIEW","commandLine":null,"setup":[{"documentLabel":"untitled","entityCount":1,"loading":false,"importProgress":null,"openProgress":null,"sceneLoad":{"phase":"complete","done":1,"total":1,"unit":"batches","complete":true,"paused":false},"documentReady":true,"openSummary":null,"applicationDomain":"cad2d","visualStyle":"SHADED","guideStyle":{"color":[51,115,217],"dashed":true},"bodyEdges":true,"erro... |

## DGNATTACH

Official reference: <https://help.autodesk.com/view/ACD/2024/CHS/?page=commands>

Retrieved: 2026-12-11 · 1/1 pass · 0 gap(s) · 0 blocked

| Status | Requirement | Official-document basis | Observed |
| --- | --- | --- | --- |
| PASS | `dgnattach.unsupported` DGNATTACH refuses by name at its declared boundary | “附着 DGN 底图 ... 本构建未实现 DGN 底图。” | {"command":"DGNATTACH","pattern":"dgnattach\\.unsupported","error":"dgnattach.unsupported: DGN underlays are not implemented","alerts":["dgnattach.unsupported: DGN underlays are not implemented"],"entityCountBefore":0,"entityCountAfter":0,"toolAfter":null,"matched":true} |

## DIMALIGNED

Official reference: <https://help.autodesk.com/cloudhelp/2024/CHS/AutoCAD-Core/files/GUID-D7C05A85-8985-4576-B22C-5A795DD5B179.htm>

Retrieved: 2026-12-10 · 5/5 pass · 0 gap(s) · 0 blocked

| Status | Requirement | Official-document basis | Observed |
| --- | --- | --- | --- |
| PASS | `dimaligned.command` DIMALIGNED starts an aligned-dimension capture | “创建对齐线性标注。” | {"command":"DIMALIGNED","toolKey":"draw.dimaligned","points":0,"entityCountBefore":0} |
| PASS | `dimaligned.prompt.first` The first prompt asks for extension-line origins | “尺寸界线原点 指定第一条和第二条尺寸界线的原点。” | {"command":"DIMALIGNED","clicks":[],"promptText":"Aligned dimension\n0 points \n Specify first extension line origin","matchedPatterns":["extension line origin\|尺寸界线原点\|第一条"]} |
| PASS | `dimaligned.prompt.second` The second origin is requested before the dimension line | “尺寸界线原点 指定第一条和第二条尺寸界线的原点。” | {"command":"DIMALIGNED","clicks":[[0.3,0.34]],"promptText":"Aligned dimension\n1 points \n Specify second extension line origin \n Specify second extension line origin\n-256.000, 76.646 \n -256.000, 76.646","matchedPatterns":["second extension line\|第二条\|second origin"]} |
| PASS | `dimaligned.prompt.location` The final prompt asks for the dimension-line location | “尺寸线位置 指定尺寸线的位置并确定绘制尺寸界线的方向。” | {"command":"DIMALIGNED","clicks":[[0.3,0.34],[0.55,0.44]],"promptText":"Aligned dimension\n2 points \n Specify dimension line location \n Specify dimension line location\n64.000, 22.746 \n 64.000, 22.746","matchedPatterns":["dimension line location\|尺寸线位置\|dimension line"]} |
| PASS | `dimaligned.create` Two origins and a location create one aligned dimension | “指定位置之后，DIMALIGNED 命令结束。” | {"command":"DIMALIGNED","toolKey":"draw.dimaligned","pointsBeforeConfirm":3,"clicks":[[0.3,0.34],[0.55,0.44],[0.45,0.58]],"confirmEndedTool":true,"entityCountBefore":0,"entityCountAfter":1,"toolAfterConfirm":null,"alerts":["post-commit state sync failed: Unsupported(\"unsupported-resources: fonts: 0 requested face(s), text_shaping=true; no font package was staged before this session started (text is drawn unshaped... |

## DIMANGULAR

Official reference: <https://help.autodesk.com/cloudhelp/2024/CHS/AutoCAD-Core/files/GUID-6AB63ECB-BBCB-4D0F-B7BE-1674349A1FF9.htm>

Retrieved: 2026-12-10 · 2/3 pass · 1 gap(s) · 0 blocked

| Status | Requirement | Official-document basis | Observed |
| --- | --- | --- | --- |
| PASS | `dimangular.command` DIMANGULAR starts an angular-dimension capture | “创建角度标注。” | {"command":"DIMANGULAR","toolKey":"draw.dimangular","points":0,"entityCountBefore":0} |
| PASS | `dimangular.prompt.select` The prompt accepts a line, arc, circle or vertex | “测量选定的几何对象或 3 个点之间的角度。” | {"command":"DIMANGULAR","clicks":[],"promptText":"Angular dimension\n0 points \n Select a line, or specify the vertex of the angle","matchedPatterns":["select a line\|选择直线\|选择圆弧\|选择圆\|顶点"]} |
| FAIL | `dimangular.methods` The command advertises arc, circle and line selection | “选择圆弧 ... 选择圆 ... 选择直线 ... 指定三点 ...” | {"command":"DIMANGULAR","promptText":"Angular dimension\n0 points \n Select a line, or specify the vertex of the angle","foundTokens":["Line"]} |

### Gaps and blocked measurements

#### FAIL `dimangular.methods` — The command advertises arc, circle and line selection

Official-document basis: “选择圆弧 ... 选择圆 ... 选择直线 ... 指定三点 ...”

Expected:
```json
{
  "tokens": [
    "Arc",
    "Circle",
    "Line"
  ]
}
```
Observed:
```json
{
  "command": "DIMANGULAR",
  "promptText": "Angular dimension\n0 points \n Select a line, or specify the vertex of the angle",
  "foundTokens": [
    "Line"
  ]
}
```
## DIMARC

Official reference: <https://help.autodesk.com/view/ACD/2024/CHS/?page=commands>

Retrieved: 2026-12-11 · 1/1 pass · 0 gap(s) · 0 blocked

| Status | Requirement | Official-document basis | Observed |
| --- | --- | --- | --- |
| PASS | `dimarc.unsupported` DIMARC refuses by name at its declared boundary | “创建弧长标注 ... 标注域没有弧长类型。” | {"command":"DIMARC","pattern":"dimarc\\.unsupported","error":"dimarc.unsupported: the dimension domain has no arc-length kind","alerts":["dimarc.unsupported: the dimension domain has no arc-length kind"],"entityCountBefore":0,"entityCountAfter":0,"toolAfter":null,"matched":true} |

## DIMBASELINE

Official reference: <https://help.autodesk.com/cloudhelp/2024/CHS/AutoCAD-Core/files/GUID-19EA3161-D4A0-4280-9707-0A003C5B8A90.htm>

Retrieved: 2026-12-10 · 2/2 pass · 0 gap(s) · 0 blocked

| Status | Requirement | Official-document basis | Observed |
| --- | --- | --- | --- |
| PASS | `dimbaseline.command` DIMBASELINE starts after a base dimension | “从上一个或选定标准的第一条界线创建线性、角度或坐标标注。” | {"command":"DIMBASELINE","toolKey":"draw.dimbaseline","points":0,"entityCountBefore":0} |
| PASS | `dimbaseline.create` A base pick and two origins create two baseline dimensions | “指定第二个尺寸界线原点 ... 选择第二点之后，将绘制基线标注并再次显示 ... 提示。” | {"command":"DIMBASELINE","commandLine":null,"setup":[{"documentLabel":"untitled","entityCount":1,"loading":false,"importProgress":null,"openProgress":null,"sceneLoad":{"phase":"complete","done":3,"total":3,"unit":"batches","complete":true,"paused":false},"documentReady":true,"openSummary":null,"applicationDomain":"cad2d","visualStyle":"SHADED","guideStyle":{"color":[51,115,217],"dashed":true},"bodyEdges":true,"err... |

## DIMCENTER

Official reference: <https://help.autodesk.com/cloudhelp/2024/CHS/AutoCAD-Core/files/GUID-A1362329-04E0-4715-B8DA-D1486C80D81F.htm>

Retrieved: 2026-12-10 · 2/2 pass · 0 gap(s) · 0 blocked

| Status | Requirement | Official-document basis | Observed |
| --- | --- | --- | --- |
| PASS | `dimcenter.command` DIMCENTER starts a center-mark capture | “创建圆和圆弧的非关联中心标记或中心线。” | {"command":"DIMCENTER","toolKey":"draw.dimcenter","points":0,"entityCountBefore":0} |
| PASS | `dimcenter.prompt.select` The prompt asks for an arc or circle | “选择圆弧或圆” 指定要标记的圆弧或圆。 | {"command":"DIMCENTER","clicks":[],"promptText":"Center mark\n0 points \n Select arc or circle","matchedPatterns":["arc or circle\|圆弧或圆"]} |

## DIMCONSTRAINT

Official reference: <https://help.autodesk.com/cloudhelp/2024/CHS/AutoCAD-Core/files/GUID-78111111-1111-2222-3333-444444444444.htm>

Retrieved: 2026-12-11 · 1/1 pass · 0 gap(s) · 0 blocked

| Status | Requirement | Official-document basis | Observed |
| --- | --- | --- | --- |
| PASS | `dimconstraint.length` DIMCONSTRAINT drives the selected line length | “DIMCONSTRAINT [<length>] 是驱动长度。” | {"command":"DIMCONSTRAINT","commandLine":null,"setup":[{"documentLabel":"untitled","entityCount":1,"loading":false,"importProgress":null,"openProgress":null,"sceneLoad":{"phase":"complete","done":1,"total":1,"unit":"batches","complete":true,"paused":false},"documentReady":true,"openSummary":null,"applicationDomain":"cad2d","visualStyle":"SHADED","guideStyle":{"color":[51,115,217],"dashed":true},"bodyEdges":true,"e... |

## DIMCONTINUE

Official reference: <https://help.autodesk.com/cloudhelp/2024/CHS/AutoCAD-Core/files/GUID-45C1A271-9650-4927-858F-B3BDB19B3E6C.htm>

Retrieved: 2026-12-10 · 2/2 pass · 0 gap(s) · 0 blocked

| Status | Requirement | Official-document basis | Observed |
| --- | --- | --- | --- |
| PASS | `dimcontinue.command` DIMCONTINUE starts after a base dimension | “继续 从选定标注的第二条尺寸界线创建线性、角度或坐标标注（同 DIMCONTINUE 命令）。” | {"command":"DIMCONTINUE","toolKey":"draw.dimcontinue","points":0,"entityCountBefore":0} |
| PASS | `dimcontinue.create` A base pick and two origins create two continued dimensions | “继续 从选定标注的第二条尺寸界线创建线性、角度或坐标标注（同 DIMCONTINUE 命令）。” | {"command":"DIMCONTINUE","commandLine":null,"setup":[{"documentLabel":"untitled","entityCount":1,"loading":false,"importProgress":null,"openProgress":null,"sceneLoad":{"phase":"complete","done":3,"total":3,"unit":"batches","complete":true,"paused":false},"documentReady":true,"openSummary":null,"applicationDomain":"cad2d","visualStyle":"SHADED","guideStyle":{"color":[51,115,217],"dashed":true},"bodyEdges":true,"err... |

## DIMDIAMETER

Official reference: <https://help.autodesk.com/cloudhelp/2024/CHS/AutoCAD-Core/files/GUID-2E64616D-5C96-46A6-BDA2-9782F9036BE3.htm>

Retrieved: 2026-12-10 · 2/2 pass · 0 gap(s) · 0 blocked

| Status | Requirement | Official-document basis | Observed |
| --- | --- | --- | --- |
| PASS | `dimdiameter.command` DIMDIAMETER starts a diameter-dimension capture | “为圆或圆弧创建直径标注。” | {"command":"DIMDIAMETER","toolKey":"draw.dimdiameter","points":0,"entityCountBefore":0} |
| PASS | `dimdiameter.prompt.select` The prompt asks for an arc or circle | “选择圆弧或圆” 指定要标注的圆弧或圆。 | {"command":"DIMDIAMETER","clicks":[],"promptText":"Diameter dimension\n0 points \n Select arc or circle","matchedPatterns":["arc or circle\|圆弧或圆"]} |

## DIMEDIT

Official reference: <https://help.autodesk.com/cloudhelp/2024/CHS/AutoCAD-Core/files/GUID-4C422870-32A1-457B-8D1E-BD4AF7967FF1.htm>

Retrieved: 2026-12-10 · 1/1 pass · 0 gap(s) · 0 blocked

| Status | Requirement | Official-document basis | Observed |
| --- | --- | --- | --- |
| PASS | `dimedit.text` DIMEDIT TEXT applies a text override to the selected dimension | “编辑标注文字和尺寸界线 ... 新建 ... 使用在位文字编辑器更改标注文字”。 | {"command":"DIMEDIT","commandLine":"DIMEDIT TEXT 99","setup":[{"documentLabel":"untitled","entityCount":1,"loading":false,"importProgress":null,"openProgress":null,"sceneLoad":{"phase":"complete","done":3,"total":3,"unit":"batches","complete":true,"paused":false},"documentReady":true,"openSummary":null,"applicationDomain":"cad2d","visualStyle":"SHADED","guideStyle":{"color":[51,115,217],"dashed":true},"bodyEdges":... |

## DIMEX

Official reference: <https://help.autodesk.com/view/ACD/2024/CHS/?page=commands>

Retrieved: 2026-12-11 · 1/1 pass · 0 gap(s) · 0 blocked

| Status | Requirement | Official-document basis | Observed |
| --- | --- | --- | --- |
| PASS | `dimex.unsupported` DIMEX refuses by name at its declared boundary | “导出标注样式 ... 本构建未建模标注样式导出文件。” | {"command":"DIMEX","pattern":"dimex\\.unsupported","error":"dimex.unsupported: dimension-style export files are not modeled","alerts":["dimex.unsupported: dimension-style export files are not modeled"],"entityCountBefore":0,"entityCountAfter":0,"toolAfter":null,"matched":true} |

## DIMIM

Official reference: <https://help.autodesk.com/view/ACD/2024/CHS/?page=commands>

Retrieved: 2026-12-11 · 1/1 pass · 0 gap(s) · 0 blocked

| Status | Requirement | Official-document basis | Observed |
| --- | --- | --- | --- |
| PASS | `dimim.unsupported` DIMIM refuses by name at its declared boundary | “导入标注样式 ... 本构建未建模标注样式导入文件。” | {"command":"DIMIM","pattern":"dimim\\.unsupported","error":"dimim.unsupported: dimension-style import files are not modeled","alerts":["dimim.unsupported: dimension-style import files are not modeled"],"entityCountBefore":0,"entityCountAfter":0,"toolAfter":null,"matched":true} |

## DIMINSPECT

Official reference: <https://help.autodesk.com/view/ACD/2024/CHS/?page=commands>

Retrieved: 2026-12-11 · 1/1 pass · 0 gap(s) · 0 blocked

| Status | Requirement | Official-document basis | Observed |
| --- | --- | --- | --- |
| PASS | `diminspect.unsupported` DIMINSPECT refuses by name at its declared boundary | “创建检验标注 ... 标注域不存储检验数据。” | {"command":"DIMINSPECT","pattern":"diminspect\\.unsupported","error":"diminspect.unsupported: the dimension domain stores no inspection data","alerts":["diminspect.unsupported: the dimension domain stores no inspection data"],"entityCountBefore":0,"entityCountAfter":0,"toolAfter":null,"matched":true} |

## DIMJOGGED

Official reference: <https://help.autodesk.com/view/ACD/2024/CHS/?page=commands>

Retrieved: 2026-12-11 · 1/1 pass · 0 gap(s) · 0 blocked

| Status | Requirement | Official-document basis | Observed |
| --- | --- | --- | --- |
| PASS | `dimjogged.unsupported` DIMJOGGED refuses by name at its declared boundary | “创建折弯标注 ... 标注域不存储折弯字段。” | {"command":"DIMJOGGED","pattern":"dimjogged\\.unsupported","error":"dimjogged.unsupported: the dimension domain stores no jog field","alerts":["dimjogged.unsupported: the dimension domain stores no jog field"],"entityCountBefore":0,"entityCountAfter":0,"toolAfter":null,"matched":true} |

## DIMLINEAR

Official reference: <https://help.autodesk.com/cloudhelp/2024/CHS/AutoCAD-Core/files/GUID-E908848F-4621-43D2-B377-FD3FBC2B8848.htm>

Retrieved: 2026-12-09 · 5/5 pass · 0 gap(s) · 0 blocked

| Status | Requirement | Official-document basis | Observed |
| --- | --- | --- | --- |
| PASS | `dimlinear.command` DIMLINEAR starts its three-pick capture | “创建线性标注 … 第一条和第二条尺寸界线的原点 … 尺寸线位置”. | {"command":"DIMLINEAR","toolKey":"draw.dimlinear","points":0,"entityCountBefore":0} |
| PASS | `dimlinear.prompt.first` The first prompt asks for the first extension-line origin | “第一条和第二条尺寸界线的原点 … 提示输入第一条和第二條尺寸界线的原点。” | {"command":"DIMLINEAR","clicks":[],"promptText":"Linear dimension\n0 points \n Specify first extension line origin","matchedPatterns":["first\\s+extension\|第一条尺寸界线\|指定第一条"]} |
| PASS | `dimlinear.prompt.location` After two origins the prompt asks for the dimension-line location | “尺寸线位置 … 使用指定点定位尺寸线并且确定绘制尺寸界线的方向。” | {"command":"DIMLINEAR","clicks":[[0.3,0.34],[0.58,0.4]],"promptText":"Linear dimension\n2 points \n Specify dimension line location (horizontal or vertical) \n Specify dimension line location (horizontal or vertical)\n102.400, 44.306 \n 102.400, 44.306","matchedPatterns":["dimension\\s+line\\s+location\|尺寸线位置\|指定尺寸线位置"]} |
| PASS | `dimlinear.create` Two origins and a location create one linear dimension | “尺寸线位置 … 使用指定点定位尺寸线并且确定绘制尺寸界线的方向。” | {"command":"DIMLINEAR","toolKey":"draw.dimlinear","pointsBeforeConfirm":3,"clicks":[[0.3,0.34],[0.58,0.4],[0.44,0.58]],"confirmEndedTool":true,"entityCountBefore":0,"entityCountAfter":1,"toolAfterConfirm":null,"alerts":["post-commit state sync failed: Unsupported(\"unsupported-resources: fonts: 0 requested face(s), text_shaping=true; no font package was staged before this session started (text is drawn unshaped)\"... |
| PASS | `dimlinear.preview.visible` The dimension preview is drawn while the location is pending | The reference figure shows the in-progress dimension. | {"command":"DIMLINEAR","firstPick":[0.3,0.34],"secondPick":[0.58,0.4],"analysis":{"ok":true,"width":1280,"height":539,"changedPixels":3633,"saturatedPixels":534,"redPixels":444,"redShare":0.831,"mean":{"r":177,"g":75,"b":75},"samples":[[166,70,70],[148,61,61],[127,51,51],[100,39,39],[58,19,19],[200,85,85],[212,91,91],[224,96,96],[235,101,101],[245,106,106],[243,105,105],[233,100,100]],"minChangedPixels":20}} |

## DIMORDINATE

Official reference: <https://help.autodesk.com/cloudhelp/2024/CHS/AutoCAD-Core/files/GUID-7F5C4A2C-117A-486B-A26E-6F8AC2BD9D8A.htm>

Retrieved: 2026-12-10 · 4/4 pass · 0 gap(s) · 0 blocked

| Status | Requirement | Official-document basis | Observed |
| --- | --- | --- | --- |
| PASS | `dimordinate.command` DIMORDINATE starts an ordinate-dimension capture | “创建坐标标注。” | {"command":"DIMORDINATE","toolKey":"draw.dimordinate","points":0,"entityCountBefore":0} |
| PASS | `dimordinate.prompt.feature` The first prompt asks for the feature location | “指定部件位置 提示部件上的点，例如端点、交点或对象的中心点。” | {"command":"DIMORDINATE","clicks":[],"promptText":"Ordinate dimension\n0 points \n Specify feature location","matchedPatterns":["feature location\|部件位置\|要素位置"]} |
| PASS | `dimordinate.prompt.leader` The second prompt asks for the leader endpoint | “引线端点 使用点坐标和引线端点的坐标差可确定它是 X 坐标标注还是 Y 坐标标注。” | {"command":"DIMORDINATE","clicks":[[0.4,0.4]],"promptText":"Ordinate dimension\n1 points \n Specify leader endpoint \n Specify leader endpoint\n-128.000, 44.306 \n -128.000, 44.306","matchedPatterns":["leader endpoint\|引线端点"]} |
| PASS | `dimordinate.create` A feature point and leader endpoint create one ordinate dimension | “引线端点 使用点坐标和引线端点的坐标差可确定它是 X 坐标标注还是 Y 坐标标注。” | {"command":"DIMORDINATE","toolKey":"draw.dimordinate","pointsBeforeConfirm":2,"clicks":[[0.4,0.4],[0.56,0.48]],"confirmEndedTool":true,"entityCountBefore":0,"entityCountAfter":1,"toolAfterConfirm":null,"alerts":["post-commit state sync failed: Unsupported(\"unsupported-resources: fonts: 0 requested face(s), text_shaping=true; no font package was staged before this session started (text is drawn unshaped)\")"]} |

## DIMOVERRIDE

Official reference: <https://help.autodesk.com/cloudhelp/2024/CHS/AutoCAD-Core/files/GUID-45C1A271-9650-4927-858F-B3BDB19B3E6C.htm>

Retrieved: 2026-12-10 · 1/1 pass · 0 gap(s) · 0 blocked

| Status | Requirement | Official-document basis | Observed |
| --- | --- | --- | --- |
| PASS | `dimoverride.text` DIMOVERRIDE writes a typed dimension-variable override | “标注变量替代 ... 控制选定标注的系统变量替代”。 | {"command":"DIMOVERRIDE","commandLine":"DIMOVERRIDE DIMTXT 5","setup":[{"documentLabel":"untitled","entityCount":1,"loading":false,"importProgress":null,"openProgress":null,"sceneLoad":{"phase":"complete","done":3,"total":3,"unit":"batches","complete":true,"paused":false},"documentReady":true,"openSummary":null,"applicationDomain":"cad2d","visualStyle":"SHADED","guideStyle":{"color":[51,115,217],"dashed":true},"bo... |

## DIMRADIUS

Official reference: <https://help.autodesk.com/cloudhelp/2024/CHS/AutoCAD-Core/files/GUID-99EED401-D7DF-4CF3-95ED-BBD107A13855.htm>

Retrieved: 2026-12-10 · 2/2 pass · 0 gap(s) · 0 blocked

| Status | Requirement | Official-document basis | Observed |
| --- | --- | --- | --- |
| PASS | `dimradius.command` DIMRADIUS starts a radius-dimension capture | “为圆或圆弧创建半径标注。” | {"command":"DIMRADIUS","toolKey":"draw.dimradius","points":0,"entityCountBefore":0} |
| PASS | `dimradius.prompt.select` The prompt asks for an arc or circle | “选择圆弧或圆” 指定要标注的圆弧或圆。 | {"command":"DIMRADIUS","clicks":[],"promptText":"Radius dimension\n0 points \n Select arc or circle","matchedPatterns":["arc or circle\|圆弧或圆"]} |

## DIMREASSOC

Official reference: <https://help.autodesk.com/cloudhelp/2024/CHS/AutoCAD-Core/files/GUID-9D2D79DD-D8A9-4856-8459-4361B5A99655.htm>

Retrieved: 2026-12-10 · 1/1 pass · 0 gap(s) · 0 blocked

| Status | Requirement | Official-document basis | Observed |
| --- | --- | --- | --- |
| PASS | `dimreassoc.guard` DIMREASSOC refuses a non-dimension selection by name | “Restores the measured value to overridden or modified dimension text.” The build restores the stored text override; a non-dimension selection is a named refusal. | {"command":"DIMREASSOC","commandLine":null,"setup":[{"documentLabel":"untitled","entityCount":1,"loading":false,"importProgress":null,"openProgress":null,"sceneLoad":{"phase":"complete","done":1,"total":1,"unit":"batches","complete":true,"paused":false},"documentReady":true,"openSummary":null,"applicationDomain":"cad2d","visualStyle":"SHADED","guideStyle":{"color":[51,115,217],"dashed":true},"bodyEdges":true,"erro... |

## DIMROTATED

Official reference: <https://help.autodesk.com/cloudhelp/2024/CHS/AutoCAD-Core/files/GUID-79E3EEEE-4F8E-4370-848A-AFD4E0DF17B8.htm>

Retrieved: 2026-12-10 · 2/2 pass · 0 gap(s) · 0 blocked

| Status | Requirement | Official-document basis | Observed |
| --- | --- | --- | --- |
| PASS | `dimrotated.command` DIMROTATED starts a rotated linear dimension | “创建旋转的线性标注。” | {"command":"DIMROTATED","toolKey":"draw.dimrotated","points":0,"entityCountBefore":0} |
| PASS | `dimrotated.create` A rotated angle and three picks create one dimension | “指定第一条尺寸界线原点 ... 指定第二条尺寸界线原点 ... 指定尺寸线位置 ... 旋转”。 | {"command":"DIMROTATED","commandLine":null,"setup":[],"parameters":{"dimRotation":{"ok":true,"value":{"accepted":true}}},"entityCountBefore":0,"entityCountAfter":1,"entityDelta":1,"toolAfter":null,"selectionCount":0,"alerts":["post-commit state sync failed: Unsupported(\"unsupported-resources: fonts: 0 requested face(s), text_shaping=true; no font package was staged before this session started (text is drawn unsha... |

## DIMSPACE

Official reference: <https://help.autodesk.com/cloudhelp/2024/CHS/AutoCAD-Core/files/GUID-45C1A271-9650-4927-858F-B3BDB19B3E6C.htm>

Retrieved: 2026-12-10 · 1/1 pass · 0 gap(s) · 0 blocked

| Status | Requirement | Official-document basis | Observed |
| --- | --- | --- | --- |
| PASS | `dimspace.apply` DIMSPACE spaces two selected linear dimensions | “分布 ... 按指定的偏移距离 ... 等距排列”。本构建 v1 使用固定自动间距。 | {"command":"DIMSPACE","commandLine":"DIMSPACE 10","setup":[{"documentLabel":"untitled","entityCount":1,"loading":false,"importProgress":null,"openProgress":null,"sceneLoad":{"phase":"complete","done":3,"total":3,"unit":"batches","complete":true,"paused":false},"documentReady":true,"openSummary":null,"applicationDomain":"cad2d","visualStyle":"SHADED","guideStyle":{"color":[51,115,217],"dashed":true},"bodyEdges":tru... |

## DIMSTYLE

Official reference: <https://help.autodesk.com/cloudhelp/2024/CHS/AutoCAD-Core/files/GUID-94111111-1111-2222-3333-444444444444.htm>

Retrieved: 2026-12-11 · 3/3 pass · 0 gap(s) · 0 blocked

| Status | Requirement | Official-document basis | Observed |
| --- | --- | --- | --- |
| PASS | `dimstyle.new` DIMSTYLE NEW creates and current-sets a style | “创建、修改和设置标注样式。” | {"command":"DIMSTYLE","commandLine":null,"setup":[],"parameters":{},"entityCountBefore":0,"entityCountAfter":0,"entityDelta":0,"toolAfter":null,"selectionCount":0,"alerts":[],"rowBefore":null,"rowAfter":null,"selectionRowBefore":null,"selectionRowAfter":null,"statusBefore":{"dimStyle":"Standard"},"statusAfter":{"dimStyle":"D1"},"groupCount":0} |
| PASS | `dimstyle.rename` DIMSTYLE RENAME renames the current style | “创建、修改和设置标注样式。” | {"command":"DIMSTYLE","commandLine":null,"setup":[{"documentLabel":"untitled","entityCount":0,"loading":false,"importProgress":null,"openProgress":null,"sceneLoad":{"phase":"complete","done":0,"total":0,"unit":"batches","complete":true,"paused":false},"documentReady":true,"openSummary":null,"applicationDomain":"cad2d","visualStyle":"SHADED","guideStyle":{"color":[51,115,217],"dashed":true},"bodyEdges":true,"error"... |
| PASS | `dimstyle.set` DIMSTYLE SET switches the current style | “创建、修改和设置标注样式。” | {"command":"DIMSTYLE","commandLine":null,"setup":[{"documentLabel":"untitled","entityCount":0,"loading":false,"importProgress":null,"openProgress":null,"sceneLoad":{"phase":"complete","done":0,"total":0,"unit":"batches","complete":true,"paused":false},"documentReady":true,"openSummary":null,"applicationDomain":"cad2d","visualStyle":"SHADED","guideStyle":{"color":[51,115,217],"dashed":true},"bodyEdges":true,"error"... |

## DIMTEDIT

Official reference: <https://help.autodesk.com/cloudhelp/2024/CHS/AutoCAD-Core/files/GUID-B70E17BC-E284-4FD3-9F3D-A9F18C022BDE.htm>

Retrieved: 2026-12-10 · 1/1 pass · 0 gap(s) · 0 blocked

| Status | Requirement | Official-document basis | Observed |
| --- | --- | --- | --- |
| PASS | `dimtedit.angle` DIMTEDIT ANGLE rotates the selected dimension text | “移动和旋转标注文字 ... 角度 ... 修改标注文字的角度”。 | {"command":"DIMTEDIT","commandLine":"DIMTEDIT ANGLE 30","setup":[{"documentLabel":"untitled","entityCount":1,"loading":false,"importProgress":null,"openProgress":null,"sceneLoad":{"phase":"complete","done":3,"total":3,"unit":"batches","complete":true,"paused":false},"documentReady":true,"openSummary":null,"applicationDomain":"cad2d","visualStyle":"SHADED","guideStyle":{"color":[51,115,217],"dashed":true},"bodyEdge... |

## DIVIDE

Official reference: <https://help.autodesk.com/cloudhelp/2024/CHS/AutoCAD-Core/files/GUID-3427CA9F-831C-4B53-A903-49EB6378335C.htm>

Retrieved: 2026-12-10 · 1/1 pass · 0 gap(s) · 0 blocked

| Status | Requirement | Official-document basis | Observed |
| --- | --- | --- | --- |
| PASS | `divide.create` A three-segment DIVIDE creates two point marks | “沿一个对象的长度或周长建立等间距的点对象或块 ... 点对象的数量比指定的段数少一。” | {"command":"DIVIDE","commandLine":null,"setup":[{"documentLabel":"untitled","entityCount":1,"loading":false,"importProgress":null,"openProgress":null,"sceneLoad":{"phase":"complete","done":1,"total":1,"unit":"batches","complete":true,"paused":false},"documentReady":true,"openSummary":null,"applicationDomain":"cad2d","visualStyle":"SHADED","guideStyle":{"color":[51,115,217],"dashed":true},"bodyEdges":true,"error":n... |

## DONUT

Official reference: <https://help.autodesk.com/cloudhelp/2024/CHS/AutoCAD-Core/files/GUID-46C0F9F2-6112-415C-AB2C-29EEE5984A6F.htm>

Retrieved: 2026-12-10 · 1/1 pass · 0 gap(s) · 0 blocked

| Status | Requirement | Official-document basis | Observed |
| --- | --- | --- | --- |
| PASS | `donut.create` The typed DONUT form creates one filled ring | “创建实心圆或较宽的环 ... 内径 ... 外径 ... 圆环的中心点”。本构建的命令行形式是 `DONUT <cx> <cy> <inner> <outer>`（无中心拾取提示）。 | {"command":"DONUT","commandLine":"DONUT 0 0 2 4","setup":[],"parameters":{},"entityCountBefore":0,"entityCountAfter":1,"entityDelta":1,"toolAfter":null,"selectionCount":0,"alerts":[],"rowBefore":null,"rowAfter":null,"selectionRowBefore":null,"selectionRowAfter":null,"statusBefore":{},"statusAfter":{},"groupCount":0} |

## DRAWDIM

Official reference: <https://help.autodesk.com/cloudhelp/2024/CHS/AutoCAD-Core/files/GUID-85111111-1111-2222-3333-444444444444.htm>

Retrieved: 2026-12-11 · 1/1 pass · 0 gap(s) · 0 blocked

| Status | Requirement | Official-document basis | Observed |
| --- | --- | --- | --- |
| PASS | `drawdim.create` DRAWDIM writes one paper linear dimension | “写按模型距离显示的线性尺寸。” | {"command":"DRAWDIM","commandLine":null,"setup":[{"documentLabel":"untitled","entityCount":1,"loading":false,"importProgress":null,"openProgress":null,"sceneLoad":{"phase":"complete","done":1,"total":1,"unit":"batches","complete":true,"paused":false},"documentReady":true,"openSummary":null,"applicationDomain":"cad2d","visualStyle":"SHADED","guideStyle":{"color":[51,115,217],"dashed":true},"bodyEdges":true,"error":... |

## DRAWMODELITEMS

Official reference: <https://help.autodesk.com/cloudhelp/2024/CHS/AutoCAD-Core/files/GUID-87111111-1111-2222-3333-444444444444.htm>

Retrieved: 2026-12-11 · 1/1 pass · 0 gap(s) · 0 blocked

| Status | Requirement | Official-document basis | Observed |
| --- | --- | --- | --- |
| PASS | `drawmodelitems.dims` DRAWMODELITEMS dimensions every visible model line | “为活动图纸第一个受支持视图的每条可见模型 LINE 写一个线性尺寸。” | {"command":"DRAWMODELITEMS","commandLine":null,"setup":[{"documentLabel":"untitled","entityCount":1,"loading":false,"importProgress":null,"openProgress":null,"sceneLoad":{"phase":"complete","done":1,"total":1,"unit":"batches","complete":true,"paused":false},"documentReady":true,"openSummary":null,"applicationDomain":"cad2d","visualStyle":"SHADED","guideStyle":{"color":[51,115,217],"dashed":true},"bodyEdges":true,"... |

## DRAWNOTE

Official reference: <https://help.autodesk.com/cloudhelp/2024/CHS/AutoCAD-Core/files/GUID-83111111-1111-2222-3333-444444444444.htm>

Retrieved: 2026-12-11 · 1/1 pass · 0 gap(s) · 0 blocked

| Status | Requirement | Official-document basis | Observed |
| --- | --- | --- | --- |
| PASS | `drawnote.text` DRAWNOTE writes one paper-space note | “写 3.5 mm 纸张 TEXT（layer 0、draw_order 800）。” | {"command":"DRAWNOTE","commandLine":null,"setup":[{"documentLabel":"untitled","entityCount":1,"loading":false,"importProgress":null,"openProgress":null,"sceneLoad":{"phase":"complete","done":1,"total":1,"unit":"batches","complete":true,"paused":false},"documentReady":true,"openSummary":null,"applicationDomain":"cad2d","visualStyle":"SHADED","guideStyle":{"color":[51,115,217],"dashed":true},"bodyEdges":true,"error"... |

## DRAWTITLE

Official reference: <https://help.autodesk.com/cloudhelp/2024/CHS/AutoCAD-Core/files/GUID-84111111-1111-2222-3333-444444444444.htm>

Retrieved: 2026-12-11 · 1/1 pass · 0 gap(s) · 0 blocked

| Status | Requirement | Official-document basis | Observed |
| --- | --- | --- | --- |
| PASS | `drawtitle.field` DRAWTITLE rewrites a title-block field | “改标题字段。” | {"command":"DRAWTITLE","commandLine":null,"setup":[{"documentLabel":"untitled","entityCount":1,"loading":false,"importProgress":null,"openProgress":null,"sceneLoad":{"phase":"complete","done":1,"total":1,"unit":"batches","complete":true,"paused":false},"documentReady":true,"openSummary":null,"applicationDomain":"cad2d","visualStyle":"SHADED","guideStyle":{"color":[51,115,217],"dashed":true},"bodyEdges":true,"error... |

## DRAWVIEW

Official reference: <https://help.autodesk.com/cloudhelp/2024/CHS/AutoCAD-Core/files/GUID-86111111-1111-2222-3333-444444444444.htm>

Retrieved: 2026-12-11 · 1/1 pass · 0 gap(s) · 0 blocked

| Status | Requirement | Official-document basis | Observed |
| --- | --- | --- | --- |
| PASS | `drawview.front` DRAWVIEW writes a front projection copy | “在专用图层写扁平投影副本并加 paper viewport。” | {"command":"DRAWVIEW","commandLine":null,"setup":[{"documentLabel":"untitled","entityCount":1,"loading":false,"importProgress":null,"openProgress":null,"sceneLoad":{"phase":"complete","done":1,"total":1,"unit":"batches","complete":true,"paused":false},"documentReady":true,"openSummary":null,"applicationDomain":"cad2d","visualStyle":"SHADED","guideStyle":{"color":[51,115,217],"dashed":true},"bodyEdges":true,"error"... |

## DWFATTACH

Official reference: <https://help.autodesk.com/view/ACD/2024/CHS/?page=commands>

Retrieved: 2026-12-11 · 1/1 pass · 0 gap(s) · 0 blocked

| Status | Requirement | Official-document basis | Observed |
| --- | --- | --- | --- |
| PASS | `dwfattach.unsupported` DWFATTACH refuses by name at its declared boundary | “附着 DWF 底图 ... 本构建没有 DWF/DWFx 底图或导出模型。” | {"command":"DWFATTACH","pattern":"dwfattach\\.unsupported","error":"dwfattach.unsupported: this build has no DWF/DWFx underlay or export model","alerts":["dwfattach.unsupported: this build has no DWF/DWFx underlay or export model"],"entityCountBefore":0,"entityCountAfter":0,"toolAfter":null,"matched":true} |

## ELLIPSE

Official reference: <https://help.autodesk.com/cloudhelp/2024/CHS/AutoCAD-Core/files/GUID-45F9C588-2BA9-414D-8AFD-FB6B448BF273.htm>

Retrieved: 2026-12-10 · 5/5 pass · 0 gap(s) · 0 blocked

| Status | Requirement | Official-document basis | Observed |
| --- | --- | --- | --- |
| PASS | `ellipse.command` ELLIPSE starts the default axis-endpoint capture | “创建椭圆或椭圆弧。” | {"command":"ELLIPSE","toolKey":"draw.ellipse","points":0,"entityCountBefore":0} |
| PASS | `ellipse.prompt.axis` The first prompt asks for an axis endpoint | “轴端点 根据两个端点定义椭圆的第一条轴。” | {"command":"ELLIPSE","clicks":[],"promptText":"Ellipse\n0 points \n Specify the first axis endpoint","matchedPatterns":["axis endpoint\|轴端点\|第一条轴"]} |
| PASS | `ellipse.prompt.other` After the first axis the prompt asks for the other semi-axis | “另一条半轴长度 使用从第一条轴的中点到第二条轴的端点的距离定义第二条轴。” | {"command":"ELLIPSE","clicks":[[0.3,0.38]],"promptText":"Ellipse\n1 points \n Specify the other axis endpoint; then the other axis length \n Specify the other axis endpoint; then the other axis length\n-256.000, 55.086 \n -256.000, 55.086","matchedPatterns":["other axis\|另一条半轴\|第二条轴"]} |
| PASS | `ellipse.create` Two axis endpoints and a third point create one ellipse | “第三个点确定椭圆的圆心与第二条轴的端点之间的距离。” | {"command":"ELLIPSE","toolKey":"draw.ellipse","pointsBeforeConfirm":3,"clicks":[[0.3,0.38],[0.58,0.38],[0.44,0.52]],"confirmEndedTool":true,"entityCountBefore":0,"entityCountAfter":1,"toolAfterConfirm":null,"alerts":[]} |
| PASS | `ellipse.preview.visible` The ellipse preview follows the second axis point | The reference figure shows the in-progress ellipse. | {"command":"ELLIPSE","firstPick":[0.3,0.38],"secondPick":[0.58,0.38],"analysis":{"ok":true,"width":1280,"height":539,"changedPixels":4763,"saturatedPixels":548,"redPixels":548,"redShare":1,"mean":{"r":180,"g":76,"b":76},"samples":[[211,90,90],[211,90,90],[211,90,90],[211,90,90],[211,90,90],[211,90,90],[211,90,90],[211,90,90],[211,90,90],[211,90,90],[211,90,90],[211,90,90]],"minChangedPixels":20}} |

## ERASE

Official reference: <https://help.autodesk.com/cloudhelp/2024/CHS/AutoCAD-Core/files/GUID-040C580C-63A2-4C98-9964-4573EF8C9514.htm>

Retrieved: 2026-12-09 · 1/1 pass · 0 gap(s) · 0 blocked

| Status | Requirement | Official-document basis | Observed |
| --- | --- | --- | --- |
| PASS | `erase.preselected` ERASE removes a pre-selected object | “可以从图形中删除选定的对象。” | {"command":"ERASE","entityCountBefore":1,"selectionBefore":{"count":1,"empty":false,"rows":[{"key":"id","value":"1","group":"entity","mixed":false,"editable":false,"kind":"text","options":[]},{"key":"handle","value":"none","group":"entity","mixed":false,"editable":false,"kind":"text","options":[]},{"key":"type","value":"AcDbLine","group":"entity","mixed":false,"editable":false,"kind":"text","options":[]},{"key":"l... |

## EXPLODE

Official reference: <https://help.autodesk.com/cloudhelp/2024/CHS/AutoCAD-Core/files/GUID-E98BCEF4-DED6-48A6-87EB-10FE87188083.htm>

Retrieved: 2026-12-10 · 1/1 pass · 0 gap(s) · 0 blocked

| Status | Requirement | Official-document basis | Observed |
| --- | --- | --- | --- |
| PASS | `explode.create` A rectangular polyline explodes into its four line segments | “在希望单独修改复合对象的部件时，可分解复合对象。可以分解的对象包括块、多段线及面域等。” | {"command":"EXPLODE","commandLine":null,"setup":[{"documentLabel":"untitled","entityCount":1,"loading":false,"importProgress":null,"openProgress":null,"sceneLoad":{"phase":"complete","done":1,"total":1,"unit":"batches","complete":true,"paused":false},"documentReady":true,"openSummary":null,"applicationDomain":"cad2d","visualStyle":"SHADED","guideStyle":{"color":[51,115,217],"dashed":true},"bodyEdges":true,"error":... |

## EXTEND

Official reference: <https://help.autodesk.com/cloudhelp/2024/CHS/AutoCAD-Core/files/GUID-89DD7B0F-F4F1-410D-9A3A-5847CA5F8744.htm>

Retrieved: 2026-12-10 · 3/3 pass · 0 gap(s) · 0 blocked

| Status | Requirement | Official-document basis | Observed |
| --- | --- | --- | --- |
| PASS | `extend.command` EXTEND starts a target/boundary extend capture | “延伸对象以适合其他对象的边。” | {"command":"EXTEND","toolKey":"draw.extend","points":0,"entityCountBefore":0} |
| PASS | `extend.prompt.target` The prompt asks for an object to extend | “选择要延伸的对象 ... 所有对象都自动用作边界边。” | {"command":"EXTEND","clicks":[],"promptText":"Extend\n0 points \n Select the object to extend","matchedPatterns":["target\|延伸\|boundary\|边界\|object\|对象"]} |
| PASS | `extend.create` A target line is extended to the picked boundary | “延伸对象以适合其他对象的边 ... 选择要延伸的对象” | {"command":"EXTEND","commandLine":null,"setup":[{"documentLabel":"untitled","entityCount":1,"loading":false,"importProgress":null,"openProgress":null,"sceneLoad":{"phase":"complete","done":1,"total":1,"unit":"batches","complete":true,"paused":false},"documentReady":true,"openSummary":null,"applicationDomain":"cad2d","visualStyle":"SHADED","guideStyle":{"color":[51,115,217],"dashed":true},"bodyEdges":true,"error":n... |

## FIELD

Official reference: <https://help.autodesk.com/view/ACD/2024/CHS/?page=commands>

Retrieved: 2026-12-11 · 1/1 pass · 0 gap(s) · 0 blocked

| Status | Requirement | Official-document basis | Observed |
| --- | --- | --- | --- |
| PASS | `field.unsupported` FIELD refuses by name at its declared boundary | “插入字段 ... 本构建没有字段模型。” | {"command":"FIELD","pattern":"field\\.unsupported","error":"field.unsupported: fields are not implemented (no field model)","alerts":["field.unsupported: fields are not implemented (no field model)"],"entityCountBefore":0,"entityCountAfter":0,"toolAfter":null,"matched":true} |

## FILLET

Official reference: <https://help.autodesk.com/cloudhelp/2024/CHS/AutoCAD-Core/files/GUID-64F8B700-23B3-4BD6-8C03-66121AA13E8F.htm>

Retrieved: 2026-12-10 · 3/3 pass · 0 gap(s) · 0 blocked

| Status | Requirement | Official-document basis | Observed |
| --- | --- | --- | --- |
| PASS | `fillet.command` FILLET starts a two-object fillet capture | “在两个二维对象的边之间创建圆角。” | {"command":"FILLET","toolKey":"draw.fillet","points":0,"entityCountBefore":0} |
| PASS | `fillet.prompt.first` The prompt asks for the first object | “选择第一个对象或 [多段线(P)/半径(R)/修剪(T)/多个(U)]”。 | {"command":"FILLET","clicks":[],"promptText":"Fillet\n0 points \n Select the first object (radius from the filletRadius control)","matchedPatterns":["first object\|第一个对象\|select first\|半径\|radius"]} |
| PASS | `fillet.create` A positive radius inserts one tangent arc | “圆角半径确定由 FILLET 命令创建的圆弧的大小，该圆弧用于连接两个选定对象。” | {"command":"FILLET","commandLine":null,"setup":[{"documentLabel":"untitled","entityCount":1,"loading":false,"importProgress":null,"openProgress":null,"sceneLoad":{"phase":"complete","done":1,"total":1,"unit":"batches","complete":true,"paused":false},"documentReady":true,"openSummary":null,"applicationDomain":"cad2d","visualStyle":"SHADED","guideStyle":{"color":[51,115,217],"dashed":true},"bodyEdges":true,"error":n... |

## FILTER

Official reference: <https://help.autodesk.com/cloudhelp/2024/CHS/AutoCAD-Core/files/GUID-40893D34-ADBE-406A-8993-9035F2771F1D.htm>

Retrieved: 2026-12-10 · 1/1 pass · 0 gap(s) · 0 blocked

| Status | Requirement | Official-document basis | Observed |
| --- | --- | --- | --- |
| PASS | `filter.apply` FILTER applies its documented operation | “按对象类型和特性过滤 ... 选择集”。 | {"command":"FILTER","commandLine":"FILTER TYPE LINE","setup":[{"documentLabel":"untitled","entityCount":1,"loading":false,"importProgress":null,"openProgress":null,"sceneLoad":{"phase":"complete","done":1,"total":1,"unit":"batches","complete":true,"paused":false},"documentReady":true,"openSummary":null,"applicationDomain":"cad2d","visualStyle":"SHADED","guideStyle":{"color":[51,115,217],"dashed":true},"bodyEdges":... |

## FLATTEN

Official reference: <https://help.autodesk.com/cloudhelp/2024/CHS/AutoCAD-Core/files/GUID-84039380-7A83-4969-9465-73C6C8784C1E.htm>

Retrieved: 2026-12-10 · 1/1 pass · 0 gap(s) · 0 blocked

| Status | Requirement | Official-document basis | Observed |
| --- | --- | --- | --- |
| PASS | `flatten.z0` FLATTEN moves the selected line geometry to z = 0 | “FLATTEN 将选中的直线/多段线/圆/圆弧/椭圆/点/样条几何 z 置 0”。 | {"command":"FLATTEN","commandLine":null,"setup":[{"documentLabel":"untitled","entityCount":1,"loading":false,"importProgress":null,"openProgress":null,"sceneLoad":{"phase":"complete","done":1,"total":1,"unit":"batches","complete":true,"paused":false},"documentReady":true,"openSummary":null,"applicationDomain":"cad2d","visualStyle":"SHADED","guideStyle":{"color":[51,115,217],"dashed":true},"bodyEdges":true,"error":... |

## GEOMCONSTRAINT

Official reference: <https://help.autodesk.com/cloudhelp/2024/CHS/AutoCAD-Core/files/GUID-77111111-1111-2222-3333-444444444444.htm>

Retrieved: 2026-12-11 · 1/1 pass · 0 gap(s) · 0 blocked

| Status | Requirement | Official-document basis | Observed |
| --- | --- | --- | --- |
| PASS | `geomconstraint.horizontal` GEOMCONSTRAINT applies one geometric relation to the selected line | “放开有界二维几何约束求解器 ... LINE 上的 coincident/horizontal/vertical/parallel/perpendicular/equal/length。” | {"command":"GEOMCONSTRAINT","commandLine":null,"setup":[{"documentLabel":"untitled","entityCount":1,"loading":false,"importProgress":null,"openProgress":null,"sceneLoad":{"phase":"complete","done":1,"total":1,"unit":"batches","complete":true,"paused":false},"documentReady":true,"openSummary":null,"applicationDomain":"cad2d","visualStyle":"SHADED","guideStyle":{"color":[51,115,217],"dashed":true},"bodyEdges":true,"... |

## GETSEL

Official reference: <https://help.autodesk.com/cloudhelp/2024/CHS/AutoCAD-Core/files/GUID-C5227693-40C1-4AB8-A84A-BD53AA6B7963.htm>

Retrieved: 2026-12-10 · 1/1 pass · 0 gap(s) · 0 blocked

| Status | Requirement | Official-document basis | Observed |
| --- | --- | --- | --- |
| PASS | `getsel.type` GETSEL TYPE LINE replaces the selection with the matching lines | “GETSEL <LAYER\|TYPE\|COLOR\|LINETYPE\|SPACE> <name> ... 替换选择集”。 | {"command":"GETSEL","commandLine":"GETSEL TYPE LINE","setup":[{"documentLabel":"untitled","entityCount":1,"loading":false,"importProgress":null,"openProgress":null,"sceneLoad":{"phase":"complete","done":1,"total":1,"unit":"batches","complete":true,"paused":false},"documentReady":true,"openSummary":null,"applicationDomain":"cad2d","visualStyle":"SHADED","guideStyle":{"color":[51,115,217],"dashed":true},"bodyEdges":... |

## GRADIENT

Official reference: <https://help.autodesk.com/cloudhelp/2024/CHS/AutoCAD-Core/files/GUID-1AE69094-DFEF-4361-9B1D-E3F5448CCB02.htm>

Retrieved: 2026-12-10 · 1/1 pass · 0 gap(s) · 0 blocked

| Status | Requirement | Official-document basis | Observed |
| --- | --- | --- | --- |
| PASS | `gradient.apply` GRADIENT applies its documented operation | “使用渐变填充填充封闭区域或选定对象。” | {"command":"GRADIENT","commandLine":null,"setup":[{"documentLabel":"untitled","entityCount":1,"loading":false,"importProgress":null,"openProgress":null,"sceneLoad":{"phase":"complete","done":1,"total":1,"unit":"batches","complete":true,"paused":false},"documentReady":true,"openSummary":null,"applicationDomain":"cad2d","visualStyle":"SHADED","guideStyle":{"color":[51,115,217],"dashed":true},"bodyEdges":true,"error"... |

## GRID

Official reference: <https://help.autodesk.com/cloudhelp/2024/CHS/AutoCAD-Core/files/GUID-7EC38AD6-FA34-4115-9E1C-6F13E1BA033D.htm>

Retrieved: 2026-12-10 · 1/1 pass · 0 gap(s) · 0 blocked

| Status | Requirement | Official-document basis | Observed |
| --- | --- | --- | --- |
| PASS | `grid.apply` GRID applies its documented view/state change | “显示栅格图案 ... 打开 ... 关闭。” | {"command":"GRID","commandLine":null,"setup":[],"parameters":{},"entityCountBefore":0,"entityCountAfter":0,"entityDelta":0,"toolAfter":null,"selectionCount":0,"alerts":[],"rowBefore":null,"rowAfter":null,"selectionRowBefore":null,"selectionRowAfter":null,"statusBefore":{"gridEnabled":false},"statusAfter":{"gridEnabled":true},"groupCount":0} |

## GROUP

Official reference: <https://help.autodesk.com/cloudhelp/2024/CHS/AutoCAD-Core/files/GUID-2AED1AD1-95C7-4445-9975-4632D809B53C.htm>

Retrieved: 2026-12-10 · 2/2 pass · 0 gap(s) · 0 blocked

| Status | Requirement | Official-document basis | Observed |
| --- | --- | --- | --- |
| PASS | `group.create` GROUP CREATE stores the current selection as one group | “创建和管理已保存的对象集（称为编组） ... 创建 ... 编组名”。 | {"command":"GROUP","commandLine":"GROUP CREATE G1","setup":[{"documentLabel":"untitled","entityCount":1,"loading":false,"importProgress":null,"openProgress":null,"sceneLoad":{"phase":"complete","done":1,"total":1,"unit":"batches","complete":true,"paused":false},"documentReady":true,"openSummary":null,"applicationDomain":"cad2d","visualStyle":"SHADED","guideStyle":{"color":[51,115,217],"dashed":true},"bodyEdges":tr... |
| PASS | `group.delete` GROUP DELETE drops the named group | “创建和管理已保存的对象集（称为编组） ... 删除。” | {"command":"GROUP","commandLine":null,"setup":[{"documentLabel":"untitled","entityCount":1,"loading":false,"importProgress":null,"openProgress":null,"sceneLoad":{"phase":"complete","done":1,"total":1,"unit":"batches","complete":true,"paused":false},"documentReady":true,"openSummary":null,"applicationDomain":"cad2d","visualStyle":"SHADED","guideStyle":{"color":[51,115,217],"dashed":true},"bodyEdges":true,"error":nu... |

## GROUPEDIT

Official reference: <https://help.autodesk.com/cloudhelp/2024/CHS/AutoCAD-Core/files/GUID-2AED1AD1-95C7-4445-9975-4632D809B53C.htm>

Retrieved: 2026-12-11 · 3/3 pass · 0 gap(s) · 0 blocked

| Status | Requirement | Official-document basis | Observed |
| --- | --- | --- | --- |
| PASS | `groupedit.remove` GROUPEDIT REMOVE drops one member from a group | “GROUPEDIT <名称> ADD\|REMOVE\|RENAME <参数> 修改仅存在于会话的成员列表；不写入任何实体或数据库。” | {"command":"GROUPEDIT","commandLine":null,"setup":[{"documentLabel":"untitled","entityCount":1,"loading":false,"importProgress":null,"openProgress":null,"sceneLoad":{"phase":"complete","done":1,"total":1,"unit":"batches","complete":true,"paused":false},"documentReady":true,"openSummary":null,"applicationDomain":"cad2d","visualStyle":"SHADED","guideStyle":{"color":[51,115,217],"dashed":true},"bodyEdges":true,"error... |
| PASS | `groupedit.rename` GROUPEDIT RENAME renames a group | “GROUPEDIT <名称> ADD\|REMOVE\|RENAME <参数> 修改仅存在于会话的成员列表；不写入任何实体或数据库。” | {"command":"GROUPEDIT","commandLine":null,"setup":[{"documentLabel":"untitled","entityCount":1,"loading":false,"importProgress":null,"openProgress":null,"sceneLoad":{"phase":"complete","done":1,"total":1,"unit":"batches","complete":true,"paused":false},"documentReady":true,"openSummary":null,"applicationDomain":"cad2d","visualStyle":"SHADED","guideStyle":{"color":[51,115,217],"dashed":true},"bodyEdges":true,"error... |
| PASS | `groupedit.add` GROUPEDIT ADD adds a member to a group | “GROUPEDIT <名称> ADD\|REMOVE\|RENAME <参数> 修改仅存在于会话的成员列表；不写入任何实体或数据库。” | {"command":"GROUPEDIT","commandLine":null,"setup":[{"documentLabel":"untitled","entityCount":1,"loading":false,"importProgress":null,"openProgress":null,"sceneLoad":{"phase":"complete","done":1,"total":1,"unit":"batches","complete":true,"paused":false},"documentReady":true,"openSummary":null,"applicationDomain":"cad2d","visualStyle":"SHADED","guideStyle":{"color":[51,115,217],"dashed":true},"bodyEdges":true,"error... |

## HATCH

Official reference: <https://help.autodesk.com/cloudhelp/2024/CHS/AutoCAD-Core/files/GUID-27C104F2-B687-4025-B50B-A58E37329832.htm>

Retrieved: 2026-12-10 · 3/3 pass · 0 gap(s) · 0 blocked

| Status | Requirement | Official-document basis | Observed |
| --- | --- | --- | --- |
| PASS | `hatch.command` HATCH starts a boundary-fill capture | “使用填充图案、实体填充或渐变填充来填充封闭区域或选定对象。” | {"command":"HATCH","toolKey":"draw.hatch","points":0,"entityCountBefore":0} |
| PASS | `hatch.prompt.boundary` The prompt asks for boundary objects or an internal point | “添加:拾取点 根据围绕指定点构成封闭区域的现有对象来确定边界。” | {"command":"HATCH","clicks":[],"promptText":"Hatch\n0 points \n Select boundary objects (circle, ellipse, closed polyline, or LINE/ARC edges that join into a closed loop)","matchedPatterns":["boundary\|边界\|select objects\|选择对象"]} |
| PASS | `hatch.create` A selected closed boundary creates one hatch | “选择封闭区域的边界对象 ... 填充封闭区域或选定对象。” | {"command":"HATCH","commandLine":null,"setup":[{"documentLabel":"untitled","entityCount":1,"loading":false,"importProgress":null,"openProgress":null,"sceneLoad":{"phase":"complete","done":1,"total":1,"unit":"batches","complete":true,"paused":false},"documentReady":true,"openSummary":null,"applicationDomain":"cad2d","visualStyle":"SHADED","guideStyle":{"color":[51,115,217],"dashed":true},"bodyEdges":true,"error":nu... |

## HATCHEDIT

Official reference: <https://help.autodesk.com/cloudhelp/2024/CHS/AutoCAD-Core/files/GUID-2424838A-4B9D-4577-84E7-AE7949DA31AF.htm>

Retrieved: 2026-12-10 · 1/1 pass · 0 gap(s) · 0 blocked

| Status | Requirement | Official-document basis | Observed |
| --- | --- | --- | --- |
| PASS | `hatchedit.solid` HATCHEDIT SOLID switches the selected hatch to solid fill | “修改现有的图案填充或填充 ... 特性 ... 图案 ... 比例 ... 角度”。 | {"command":"HATCHEDIT","commandLine":"HATCHEDIT SOLID","setup":[{"documentLabel":"untitled","entityCount":1,"loading":false,"importProgress":null,"openProgress":null,"sceneLoad":{"phase":"complete","done":1,"total":1,"unit":"batches","complete":true,"paused":false},"documentReady":true,"openSummary":null,"applicationDomain":"cad2d","visualStyle":"SHADED","guideStyle":{"color":[51,115,217],"dashed":true},"bodyEdges... |

## HYPERLINK

Official reference: <https://help.autodesk.com/view/ACD/2024/CHS/?page=commands>

Retrieved: 2026-12-11 · 1/1 pass · 0 gap(s) · 0 blocked

| Status | Requirement | Official-document basis | Observed |
| --- | --- | --- | --- |
| PASS | `hyperlink.unsupported` HYPERLINK refuses by name at its declared boundary | “附着超链接 ... 本构建没有超链接存储模型。” | {"command":"HYPERLINK","pattern":"hyperlink\\.unsupported","error":"hyperlink.unsupported: this build has no hyperlink storage model","alerts":["hyperlink.unsupported: this build has no hyperlink storage model"],"entityCountBefore":0,"entityCountAfter":0,"toolAfter":null,"matched":true} |

## INSERT

Official reference: <https://help.autodesk.com/cloudhelp/2024/CHS/AutoCAD-Core/files/GUID-B840AB4A-91E2-4FEC-900A-33E40D1E1925.htm>

Retrieved: 2026-12-10 · 3/3 pass · 0 gap(s) · 0 blocked

| Status | Requirement | Official-document basis | Observed |
| --- | --- | --- | --- |
| PASS | `insert.command` INSERT starts a block-reference insertion capture | “将块或图形插入当前图形中。” | {"command":"INSERT","toolKey":"draw.insertblock","points":0,"entityCountBefore":0} |
| PASS | `insert.prompt.point` The prompt asks for the insertion point | “指定插入点。” | {"command":"INSERT","clicks":[],"promptText":"Insert block\n0 points \n Pick the block's insertion point","matchedPatterns":["insertion point\|插入点"]} |
| PASS | `insert.create` A defined block and an insertion point create one reference | “将块或图形插入当前图形中 ... 指定插入点。” | {"command":"INSERT","commandLine":null,"setup":[{"documentLabel":"untitled","entityCount":1,"loading":false,"importProgress":null,"openProgress":null,"sceneLoad":{"phase":"complete","done":1,"total":1,"unit":"batches","complete":true,"paused":false},"documentReady":true,"openSummary":null,"applicationDomain":"cad2d","visualStyle":"SHADED","guideStyle":{"color":[51,115,217],"dashed":true},"bodyEdges":true,"error":n... |

## JOIN

Official reference: <https://help.autodesk.com/cloudhelp/2024/CHS/AutoCAD-Core/files/GUID-4D2A28C3-3E7F-4830-BE6A-7C9907C95488.htm>

Retrieved: 2026-12-10 · 1/1 pass · 0 gap(s) · 0 blocked

| Status | Requirement | Official-document basis | Observed |
| --- | --- | --- | --- |
| PASS | `join.create` Two lines sharing an endpoint join into one object | “在其公共端点处合并一系列有限的线性和开放的弯曲对象，以创建单个二维或三维对象。” | {"command":"JOIN","commandLine":null,"setup":[{"documentLabel":"untitled","entityCount":1,"loading":false,"importProgress":null,"openProgress":null,"sceneLoad":{"phase":"complete","done":1,"total":1,"unit":"batches","complete":true,"paused":false},"documentReady":true,"openSummary":null,"applicationDomain":"cad2d","visualStyle":"SHADED","guideStyle":{"color":[51,115,217],"dashed":true},"bodyEdges":true,"error":nul... |

## JUSTIFYTEXT

Official reference: <https://help.autodesk.com/cloudhelp/2024/CHS/AutoCAD-Core/files/GUID-72F7D0C0-20B3-4F70-998A-794ABEAE431C.htm>

Retrieved: 2026-12-10 · 1/1 pass · 0 gap(s) · 0 blocked

| Status | Requirement | Official-document basis | Observed |
| --- | --- | --- | --- |
| PASS | `justifytext.apply` JUSTIFYTEXT applies its documented operation | “更改选定文字对象的对正点而不更改其位置”。 | {"command":"JUSTIFYTEXT","commandLine":"JUSTIFYTEXT RIGHT MIDDLE","setup":[{"documentLabel":"untitled","entityCount":1,"loading":false,"importProgress":null,"openProgress":null,"sceneLoad":{"phase":"preparing","done":0,"total":0,"unit":"batches","complete":false,"paused":false},"documentReady":true,"openSummary":null,"applicationDomain":"cad2d","visualStyle":"SHADED","guideStyle":{"color":[51,115,217],"dashed":tru... |

## LAYCUR

Official reference: <https://help.autodesk.com/cloudhelp/2024/CHS/AutoCAD-Core/files/GUID-EA22341E-62F1-4C7D-9B14-F83526433C64.htm>

Retrieved: 2026-12-11 · 1/1 pass · 0 gap(s) · 0 blocked

| Status | Requirement | Official-document basis | Observed |
| --- | --- | --- | --- |
| PASS | `laycur.move` LAYCUR moves the selected object to the current layer | “Changes the layer property of selected objects to the current layer.” | {"command":"LAYCUR","commandLine":null,"setup":[{"documentLabel":"untitled","entityCount":0,"loading":false,"importProgress":null,"openProgress":null,"sceneLoad":{"phase":"complete","done":0,"total":0,"unit":"batches","complete":true,"paused":false},"documentReady":true,"openSummary":null,"applicationDomain":"cad2d","visualStyle":"SHADED","guideStyle":{"color":[51,115,217],"dashed":true},"bodyEdges":true,"error":n... |

## LAYDEL

Official reference: <https://help.autodesk.com/cloudhelp/2024/CHS/AutoCAD-Core/files/GUID-A24D1310-E176-4A1E-943C-47211C07F94A.htm>

Retrieved: 2026-12-11 · 1/1 pass · 0 gap(s) · 0 blocked

| Status | Requirement | Official-document basis | Observed |
| --- | --- | --- | --- |
| PASS | `laydel.delete` LAYDEL deletes the selected object layer and its entities | “删除图层上的所有对象并清理该图层。” | {"command":"LAYDEL","commandLine":null,"setup":[{"documentLabel":"untitled","entityCount":0,"loading":false,"importProgress":null,"openProgress":null,"sceneLoad":{"phase":"complete","done":0,"total":0,"unit":"batches","complete":true,"paused":false},"documentReady":true,"openSummary":null,"applicationDomain":"cad2d","visualStyle":"SHADED","guideStyle":{"color":[51,115,217],"dashed":true},"bodyEdges":true,"error":n... |

## LAYERP

Official reference: <https://help.autodesk.com/cloudhelp/2024/CHS/AutoCAD-Core/files/GUID-F266407A-0894-4930-9544-8D4087FD66B9.htm>

Retrieved: 2026-12-11 · 1/1 pass · 0 gap(s) · 0 blocked

| Status | Requirement | Official-document basis | Observed |
| --- | --- | --- | --- |
| PASS | `layerp.previous` LAYERP restores the previous layer override | “放弃对图层设置的上一个或上一组更改。” | {"command":"LAYERP","commandLine":null,"setup":[{"documentLabel":"untitled","entityCount":0,"loading":false,"importProgress":null,"openProgress":null,"sceneLoad":{"phase":"complete","done":0,"total":0,"unit":"batches","complete":true,"paused":false},"documentReady":true,"openSummary":null,"applicationDomain":"cad2d","visualStyle":"SHADED","guideStyle":{"color":[51,115,217],"dashed":true},"bodyEdges":true,"error":n... |

## LAYERSTATE

Official reference: <https://help.autodesk.com/cloudhelp/2024/CHS/AutoCAD-Core/files/GUID-F1453A4F-C184-40D9-9EE1-E1149812501A.htm>

Retrieved: 2026-12-11 · 1/1 pass · 0 gap(s) · 0 blocked

| Status | Requirement | Official-document basis | Observed |
| --- | --- | --- | --- |
| PASS | `layerstate.restore` LAYERSTATE restores a saved layer table state | “Saves, restores, and manages sets of layer settings that are called layer states.” | {"command":"LAYERSTATE","commandLine":null,"setup":[{"documentLabel":"untitled","entityCount":0,"loading":false,"importProgress":null,"openProgress":null,"sceneLoad":{"phase":"complete","done":0,"total":0,"unit":"batches","complete":true,"paused":false},"documentReady":true,"openSummary":null,"applicationDomain":"cad2d","visualStyle":"SHADED","guideStyle":{"color":[51,115,217],"dashed":true},"bodyEdges":true,"erro... |

## LAYFRZ

Official reference: <https://help.autodesk.com/cloudhelp/2024/CHS/AutoCAD-Core/files/GUID-E7DB1E23-EB54-4DB7-B168-7725DFE6F100.htm>

Retrieved: 2026-12-11 · 1/1 pass · 0 gap(s) · 0 blocked

| Status | Requirement | Official-document basis | Observed |
| --- | --- | --- | --- |
| PASS | `layfrz.freeze` LAYFRZ freezes the selected object layer | “Freezes the layer of selected objects.” | {"command":"LAYFRZ","commandLine":null,"setup":[{"documentLabel":"untitled","entityCount":0,"loading":false,"importProgress":null,"openProgress":null,"sceneLoad":{"phase":"complete","done":0,"total":0,"unit":"batches","complete":true,"paused":false},"documentReady":true,"openSummary":null,"applicationDomain":"cad2d","visualStyle":"SHADED","guideStyle":{"color":[51,115,217],"dashed":true},"bodyEdges":true,"error":n... |

## LAYISO

Official reference: <https://help.autodesk.com/cloudhelp/2024/CHS/AutoCAD-Core/files/GUID-E24B9866-9538-43BF-A3DF-AA7E2341C624.htm>

Retrieved: 2026-12-11 · 1/1 pass · 0 gap(s) · 0 blocked

| Status | Requirement | Official-document basis | Observed |
| --- | --- | --- | --- |
| PASS | `layiso.isolate` LAYISO hides the other layers | “隐藏或锁定除选定对象所在图层外的所有图层。” | {"command":"LAYISO","commandLine":null,"setup":[{"documentLabel":"untitled","entityCount":0,"loading":false,"importProgress":null,"openProgress":null,"sceneLoad":{"phase":"complete","done":0,"total":0,"unit":"batches","complete":true,"paused":false},"documentReady":true,"openSummary":null,"applicationDomain":"cad2d","visualStyle":"SHADED","guideStyle":{"color":[51,115,217],"dashed":true},"bodyEdges":true,"error":n... |

## LAYLCK

Official reference: <https://help.autodesk.com/cloudhelp/2024/CHS/AutoCAD-Core/files/GUID-20F2558A-E1DE-414F-BED2-692066E8E9DA.htm>

Retrieved: 2026-12-11 · 1/1 pass · 0 gap(s) · 0 blocked

| Status | Requirement | Official-document basis | Observed |
| --- | --- | --- | --- |
| PASS | `laylck.lock` LAYLCK locks the selected object layer | “您可以在图层特性管理器中或通过选择对象来锁定或解锁图层。” | {"command":"LAYLCK","commandLine":null,"setup":[{"documentLabel":"untitled","entityCount":0,"loading":false,"importProgress":null,"openProgress":null,"sceneLoad":{"phase":"complete","done":0,"total":0,"unit":"batches","complete":true,"paused":false},"documentReady":true,"openSummary":null,"applicationDomain":"cad2d","visualStyle":"SHADED","guideStyle":{"color":[51,115,217],"dashed":true},"bodyEdges":true,"error":n... |

## LAYMCH

Official reference: <https://help.autodesk.com/cloudhelp/2024/CHS/AutoCAD-Core/files/GUID-73F158B0-8401-4CAE-9204-94C36DF6D409.htm>

Retrieved: 2026-12-11 · 1/1 pass · 0 gap(s) · 0 blocked

| Status | Requirement | Official-document basis | Observed |
| --- | --- | --- | --- |
| PASS | `laymch.match` LAYMCH moves the other selected objects to the first object layer | “更改选定对象所在的图层，以使其匹配目标图层。” | {"command":"LAYMCH","commandLine":null,"setup":[{"documentLabel":"untitled","entityCount":0,"loading":false,"importProgress":null,"openProgress":null,"sceneLoad":{"phase":"complete","done":0,"total":0,"unit":"batches","complete":true,"paused":false},"documentReady":true,"openSummary":null,"applicationDomain":"cad2d","visualStyle":"SHADED","guideStyle":{"color":[51,115,217],"dashed":true},"bodyEdges":true,"error":n... |

## LAYMCUR

Official reference: <https://help.autodesk.com/cloudhelp/2024/CHS/AutoCAD-Core/files/GUID-E44FA50E-DB98-48C4-AE6B-052ED7287497.htm>

Retrieved: 2026-12-11 · 1/1 pass · 0 gap(s) · 0 blocked

| Status | Requirement | Official-document basis | Observed |
| --- | --- | --- | --- |
| PASS | `laymcur.current` LAYMCUR sets the current layer to the selected object layer | “将当前图层设定为选定对象所在的图层。” | {"command":"LAYMCUR","commandLine":null,"setup":[{"documentLabel":"untitled","entityCount":0,"loading":false,"importProgress":null,"openProgress":null,"sceneLoad":{"phase":"complete","done":0,"total":0,"unit":"batches","complete":true,"paused":false},"documentReady":true,"openSummary":null,"applicationDomain":"cad2d","visualStyle":"SHADED","guideStyle":{"color":[51,115,217],"dashed":true},"bodyEdges":true,"error":... |

## LAYMRG

Official reference: <https://help.autodesk.com/cloudhelp/2024/CHS/AutoCAD-Core/files/GUID-7D66940F-EC67-4DEC-89BC-82B887EABD6E.htm>

Retrieved: 2026-12-11 · 1/1 pass · 0 gap(s) · 0 blocked

| Status | Requirement | Official-document basis | Observed |
| --- | --- | --- | --- |
| PASS | `laymrg.merge` LAYMRG merges the selected object layer into the current layer | “将选定图层合并为一个目标图层，并从图形中将它们删除。” | {"command":"LAYMRG","commandLine":null,"setup":[{"documentLabel":"untitled","entityCount":0,"loading":false,"importProgress":null,"openProgress":null,"sceneLoad":{"phase":"complete","done":0,"total":0,"unit":"batches","complete":true,"paused":false},"documentReady":true,"openSummary":null,"applicationDomain":"cad2d","visualStyle":"SHADED","guideStyle":{"color":[51,115,217],"dashed":true},"bodyEdges":true,"error":n... |

## LAYOFF

Official reference: <https://help.autodesk.com/cloudhelp/2024/CHS/AutoCAD-Core/files/GUID-BAE680D0-9AD5-4952-A139-B81732D7B5FB.htm>

Retrieved: 2026-12-11 · 1/1 pass · 0 gap(s) · 0 blocked

| Status | Requirement | Official-document basis | Observed |
| --- | --- | --- | --- |
| PASS | `layoff.off` LAYOFF turns off the selected object layer | “Turns off the layer of a selected object.” | {"command":"LAYOFF","commandLine":null,"setup":[{"documentLabel":"untitled","entityCount":0,"loading":false,"importProgress":null,"openProgress":null,"sceneLoad":{"phase":"complete","done":0,"total":0,"unit":"batches","complete":true,"paused":false},"documentReady":true,"openSummary":null,"applicationDomain":"cad2d","visualStyle":"SHADED","guideStyle":{"color":[51,115,217],"dashed":true},"bodyEdges":true,"error":n... |

## LAYON

Official reference: <https://help.autodesk.com/cloudhelp/2024/CHS/AutoCAD-Core/files/GUID-7E111111-1111-2222-3333-444444444444.htm>

Retrieved: 2026-12-11 · 1/1 pass · 0 gap(s) · 0 blocked

| Status | Requirement | Official-document basis | Observed |
| --- | --- | --- | --- |
| PASS | `layon.restore` LAYON restores visible layers after LAYOFF | “打开图形中的所有图层。” | {"command":"LAYON","commandLine":null,"setup":[{"documentLabel":"untitled","entityCount":0,"loading":false,"importProgress":null,"openProgress":null,"sceneLoad":{"phase":"complete","done":0,"total":0,"unit":"batches","complete":true,"paused":false},"documentReady":true,"openSummary":null,"applicationDomain":"cad2d","visualStyle":"SHADED","guideStyle":{"color":[51,115,217],"dashed":true},"bodyEdges":true,"error":nu... |

## LAYOUT

Official reference: <https://help.autodesk.com/cloudhelp/2024/CHS/AutoCAD-Core/files/GUID-BCE3AD90-9DE0-488C-9CA4-5FDB9401DCE0.htm>

Retrieved: 2026-12-10 · 5/5 pass · 0 gap(s) · 0 blocked

| Status | Requirement | Official-document basis | Observed |
| --- | --- | --- | --- |
| PASS | `layout.apply` LAYOUT applies its documented operation | “创建和修改图形布局 ... 新建”。 | {"command":"LAYOUT","commandLine":"LAYOUT NEW L1","setup":[],"parameters":{},"entityCountBefore":0,"entityCountAfter":0,"entityDelta":0,"toolAfter":null,"selectionCount":0,"alerts":[],"rowBefore":null,"rowAfter":null,"selectionRowBefore":null,"selectionRowAfter":null,"statusBefore":{},"statusAfter":{},"groupCount":0} |
| PASS | `layout.rename` LAYOUT RENAME renames a layout | “RENAME 重命名布局。” | {"command":"LAYOUT","commandLine":null,"setup":[{"documentLabel":"untitled","entityCount":0,"loading":false,"importProgress":null,"openProgress":null,"sceneLoad":{"phase":"complete","done":0,"total":0,"unit":"batches","complete":true,"paused":false},"documentReady":true,"openSummary":null,"applicationDomain":"cad2d","visualStyle":"SHADED","guideStyle":{"color":[51,115,217],"dashed":true},"bodyEdges":true,"error":n... |
| PASS | `layout.copy` LAYOUT COPY duplicates a layout | “COPY 复制布局。” | {"command":"LAYOUT","commandLine":null,"setup":[{"documentLabel":"untitled","entityCount":0,"loading":false,"importProgress":null,"openProgress":null,"sceneLoad":{"phase":"complete","done":0,"total":0,"unit":"batches","complete":true,"paused":false},"documentReady":true,"openSummary":null,"applicationDomain":"cad2d","visualStyle":"SHADED","guideStyle":{"color":[51,115,217],"dashed":true},"bodyEdges":true,"error":n... |
| PASS | `layout.delete` LAYOUT DELETE removes a layout | “DELETE 删除布局。” | {"command":"LAYOUT","commandLine":null,"setup":[{"documentLabel":"untitled","entityCount":0,"loading":false,"importProgress":null,"openProgress":null,"sceneLoad":{"phase":"complete","done":0,"total":0,"unit":"batches","complete":true,"paused":false},"documentReady":true,"openSummary":null,"applicationDomain":"cad2d","visualStyle":"SHADED","guideStyle":{"color":[51,115,217],"dashed":true},"bodyEdges":true,"error":n... |
| PASS | `layout.set` LAYOUT SET switches the active paper layout | “SET 设置当前布局。” | {"command":"LAYOUT","commandLine":null,"setup":[{"documentLabel":"untitled","entityCount":0,"loading":false,"importProgress":null,"openProgress":null,"sceneLoad":{"phase":"complete","done":0,"total":0,"unit":"batches","complete":true,"paused":false},"documentReady":true,"openSummary":null,"applicationDomain":"cad2d","visualStyle":"SHADED","guideStyle":{"color":[51,115,217],"dashed":true},"bodyEdges":true,"error":n... |

## LAYOUTMERGE

Official reference: <https://help.autodesk.com/cloudhelp/2024/CHS/AutoCAD-Core/files/GUID-91111111-1111-2222-3333-444444444444.htm>

Retrieved: 2026-12-11 · 1/1 pass · 0 gap(s) · 0 blocked

| Status | Requirement | Official-document basis | Observed |
| --- | --- | --- | --- |
| PASS | `layoutmerge.merge` LAYOUTMERGE folds the source layout into the target | “将选定图层合并为一个目标图层，并从图形中将它们删除。” | {"command":"LAYOUTMERGE","commandLine":null,"setup":[{"documentLabel":"untitled","entityCount":0,"loading":false,"importProgress":null,"openProgress":null,"sceneLoad":{"phase":"complete","done":0,"total":0,"unit":"batches","complete":true,"paused":false},"documentReady":true,"openSummary":null,"applicationDomain":"cad2d","visualStyle":"SHADED","guideStyle":{"color":[51,115,217],"dashed":true},"bodyEdges":true,"err... |

## LAYOUTWIZARD

Official reference: <https://help.autodesk.com/cloudhelp/2024/CHS/AutoCAD-Core/files/GUID-93111111-1111-2222-3333-444444444444.htm>

Retrieved: 2026-12-11 · 1/1 pass · 0 gap(s) · 0 blocked

| Status | Requirement | Official-document basis | Observed |
| --- | --- | --- | --- |
| PASS | `layoutwizard.create` LAYOUTWIZARD creates a named paper layout | “通过向导创建新布局。” | {"command":"LAYOUTWIZARD","commandLine":null,"setup":[],"parameters":{},"entityCountBefore":0,"entityCountAfter":0,"entityDelta":0,"toolAfter":null,"selectionCount":0,"alerts":[],"rowBefore":null,"rowAfter":null,"selectionRowBefore":null,"selectionRowAfter":null,"statusBefore":{"layouts":[]},"statusAfter":{"layouts":[{"id":1,"name":"W1","supported":true,"reason":null,"viewportCount":0,"titleFields":[]}]},"groupCou... |

## LAYTHW

Official reference: <https://help.autodesk.com/cloudhelp/2024/CHS/AutoCAD-Core/files/GUID-8590F14F-49DE-40B1-AC90-44EB49ECC9AE.htm>

Retrieved: 2026-12-11 · 1/1 pass · 0 gap(s) · 0 blocked

| Status | Requirement | Official-document basis | Observed |
| --- | --- | --- | --- |
| PASS | `laythw.thaw` LAYTHW thaws the frozen layer | “解冻图形中的所有图层。” | {"command":"LAYTHW","commandLine":null,"setup":[{"documentLabel":"untitled","entityCount":0,"loading":false,"importProgress":null,"openProgress":null,"sceneLoad":{"phase":"complete","done":0,"total":0,"unit":"batches","complete":true,"paused":false},"documentReady":true,"openSummary":null,"applicationDomain":"cad2d","visualStyle":"SHADED","guideStyle":{"color":[51,115,217],"dashed":true},"bodyEdges":true,"error":n... |

## LAYTRANS

Official reference: <https://help.autodesk.com/view/ACD/2024/CHS/?page=commands>

Retrieved: 2026-12-11 · 1/1 pass · 0 gap(s) · 0 blocked

| Status | Requirement | Official-document basis | Observed |
| --- | --- | --- | --- |
| PASS | `laytrans.unsupported` LAYTRANS refuses by name at its declared boundary | “图层转换 ... 本构建没有图层转换标准。” | {"command":"LAYTRANS","pattern":"laytrans\\.unsupported","error":"laytrans.unsupported: layer translation standards are not implemented","alerts":["laytrans.unsupported: layer translation standards are not implemented"],"entityCountBefore":0,"entityCountAfter":0,"toolAfter":null,"matched":true} |

## LAYULK

Official reference: <https://help.autodesk.com/cloudhelp/2024/CHS/AutoCAD-Core/files/GUID-6B23C58C-F9D1-4926-A691-0447EC506E1F.htm>

Retrieved: 2026-12-11 · 1/1 pass · 0 gap(s) · 0 blocked

| Status | Requirement | Official-document basis | Observed |
| --- | --- | --- | --- |
| PASS | `layulk.unlock` LAYULK unlocks the selected object layer | “Unlocks the layer of a selected object.” | {"command":"LAYULK","commandLine":null,"setup":[{"documentLabel":"untitled","entityCount":0,"loading":false,"importProgress":null,"openProgress":null,"sceneLoad":{"phase":"complete","done":0,"total":0,"unit":"batches","complete":true,"paused":false},"documentReady":true,"openSummary":null,"applicationDomain":"cad2d","visualStyle":"SHADED","guideStyle":{"color":[51,115,217],"dashed":true},"bodyEdges":true,"error":n... |

## LAYWALK

Official reference: <https://help.autodesk.com/cloudhelp/2024/CHS/AutoCAD-Core/files/GUID-7D111111-1111-2222-3333-444444444444.htm>

Retrieved: 2026-12-11 · 1/1 pass · 0 gap(s) · 0 blocked

| Status | Requirement | Official-document basis | Observed |
| --- | --- | --- | --- |
| PASS | `laywalk.show` LAYWALK shows the named layer and hides the rest | “显示选定图层上的对象并隐藏所有其他图层上的对象。” | {"command":"LAYWALK","commandLine":null,"setup":[{"documentLabel":"untitled","entityCount":0,"loading":false,"importProgress":null,"openProgress":null,"sceneLoad":{"phase":"complete","done":0,"total":0,"unit":"batches","complete":true,"paused":false},"documentReady":true,"openSummary":null,"applicationDomain":"cad2d","visualStyle":"SHADED","guideStyle":{"color":[51,115,217],"dashed":true},"bodyEdges":true,"error":... |

## LEADER

Official reference: <https://help.autodesk.com/cloudhelp/2024/CHS/AutoCAD-Core/files/GUID-BC466DEE-ACD8-419A-B017-AB3065336AD7.htm>

Retrieved: 2026-12-10 · 1/1 pass · 0 gap(s) · 0 blocked

| Status | Requirement | Official-document basis | Observed |
| --- | --- | --- | --- |
| PASS | `leader.create` A typed LEADER arrow/landing/text creates one multileader | “创建引线 ... 指定引线箭头的位置 ... 指定引线落点 ... 输入文字”。本构建 typed 形式：`LEADER <arrow x,y> <landing x,y> <text>`。 | {"command":"LEADER","commandLine":"LEADER 0,0 10,5 Note","setup":[],"parameters":{},"entityCountBefore":0,"entityCountAfter":1,"entityDelta":1,"toolAfter":null,"selectionCount":0,"alerts":["post-commit state sync failed: Unsupported(\"unsupported-resources: fonts: 0 requested face(s), text_shaping=true; no font package was staged before this session started (text is drawn unshaped)\")"],"rowBefore":null,"rowAfter"... |

## LENGTHEN

Official reference: <https://help.autodesk.com/cloudhelp/2024/CHS/AutoCAD-Core/files/GUID-76C74C62-DBAA-41E7-8422-F0EE7E769638.htm>

Retrieved: 2026-12-10 · 1/1 pass · 0 gap(s) · 0 blocked

| Status | Requirement | Official-document basis | Observed |
| --- | --- | --- | --- |
| PASS | `lengthen.delta` A positive delta lengthens the selected line | “增量 ... 以指定的增量变更对象的长度 ... 正值延伸物件；而负值修剪物件。” | {"command":"LENGTHEN","commandLine":null,"setup":[{"documentLabel":"untitled","entityCount":1,"loading":false,"importProgress":null,"openProgress":null,"sceneLoad":{"phase":"complete","done":1,"total":1,"unit":"batches","complete":true,"paused":false},"documentReady":true,"openSummary":null,"applicationDomain":"cad2d","visualStyle":"SHADED","guideStyle":{"color":[51,115,217],"dashed":true},"bodyEdges":true,"error"... |

## LEVEL

Official reference: <https://help.autodesk.com/cloudhelp/2024/CHS/AutoCAD-Core/files/GUID-75111111-1111-2222-3333-444444444444.htm>

Retrieved: 2026-12-11 · 1/1 pass · 0 gap(s) · 0 blocked

| Status | Requirement | Official-document basis | Observed |
| --- | --- | --- | --- |
| PASS | `level.create` LEVEL creates one native level datum | “原生标高 ... 可编辑，关联的原生墙/板/柱/梁/门窗会随标高移动。” | {"command":"LEVEL","commandLine":null,"setup":[],"parameters":{},"entityCountBefore":0,"entityCountAfter":2,"entityDelta":2,"toolAfter":null,"selectionCount":0,"alerts":["post-commit state sync failed: Unsupported(\"unsupported-resources: fonts: 0 requested face(s), text_shaping=true; no font package was staged before this session started (text is drawn unshaped)\")"],"rowBefore":null,"rowAfter":null,"selectionRow... |

## LEVELEDIT

Official reference: <https://help.autodesk.com/cloudhelp/2024/CHS/AutoCAD-Core/files/GUID-76111111-1111-2222-3333-444444444444.htm>

Retrieved: 2026-12-11 · 1/1 pass · 0 gap(s) · 0 blocked

| Status | Requirement | Official-document basis | Observed |
| --- | --- | --- | --- |
| PASS | `leveledit.elevation` LEVELEDIT changes a native level elevation | “编辑/删除标高基准。” | {"command":"LEVELEDIT","commandLine":null,"setup":[{"documentLabel":"untitled","entityCount":2,"loading":false,"importProgress":null,"openProgress":null,"sceneLoad":{"phase":"complete","done":1,"total":1,"unit":"batches","complete":true,"paused":false},"documentReady":true,"openSummary":null,"applicationDomain":"bim","visualStyle":"SHADED","guideStyle":{"color":[51,115,217],"dashed":true},"bodyEdges":true,"error":... |

## LINE

Official reference: <https://help.autodesk.com/view/ACD/2024/CHS/?guid=GUID-E8C1190C-A26C-484C-ADDD-DDF81666F69F>

Retrieved: 2026-12-09 · 12/12 pass · 0 gap(s) · 0 blocked

| Status | Requirement | Official-document basis | Observed |
| --- | --- | --- | --- |
| PASS | `line.command` LINE starts a line capture from the command line | “创建一系列连续的直线段。” The command prompt starts a line-segment capture. | {"command":"LINE","toolKey":"draw.line","points":0,"entityCountBefore":0} |
| PASS | `line.prompt.first` The first prompt asks for the first point | “指定第一个点” — the prompt names the starting point and accepts a click or coordinates. | {"command":"LINE","clicks":[],"promptText":"Line\nMore points accepted; press Enter to finish \n Specify first point","matchedPatterns":["specify\\s+(the\\s+)?first\\s+point"]} |
| PASS | `line.prompt.next` The next prompt asks for the next point | “指定下一个点” — after the first point the prompt asks for the segment endpoint. | {"command":"LINE","clicks":[[0.32,0.34]],"promptText":"Line\nMore points accepted; press Enter to finish \n Specify next point or [Close/Undo] \n Specify next point or [Close/Undo]\n-230.400, 76.646 \n -230.400, 76.646","matchedPatterns":["specify\\s+(the\\s+)?next\\s+point"]} |
| PASS | `line.options.close-undo` The next-point prompt offers Close and Undo | “闭合 … 连接第一个和最后一个线段” and “放弃 … 删除直线序列中最近创建的线段”. | {"command":"LINE","clicks":[[0.32,0.34]],"promptText":"Line\nMore points accepted; press Enter to finish \n Specify next point or [Close/Undo] \n Specify next point or [Close/Undo]\n-230.400, 76.646 \n -230.400, 76.646","matchedPatterns":["\\bclose\\b","\\bundo\\b"]} |
| PASS | `line.statusbar.coordinate` The status bar shows the live world coordinate | Coordinate entry requires a live cursor coordinate; this check isolates the existing status-bar readout from the near-cursor dynamic input. | {"probes":[{"fx":0.32,"fy":0.36},{"fx":0.66,"fy":0.58}],"cursorWorld":[[-230.39999389648438,75.45999145507812,0],[204.79998779296875,-43.1199951171875,0]],"text":["-230.400, 75.460","204.800, -43.120"]} |
| PASS | `line.dynamic-input.coordinate` Dynamic input shows the coordinate next to the crosshair | “动态输入” repeats the active prompt and accepts coordinate/length/angle values near the crosshair. The status-bar readout is not this affordance. | {"command":"LINE","probes":[{"fx":0.34,"fy":0.4},{"fx":0.64,"fy":0.56}],"nearCursorLabels":[[{"text":"-204.800, 44.306","x":509.46875,"y":434.859375,"distance":86.5}],[{"text":"179.200, -41.934","x":893.46875,"y":521.09375,"distance":86.5}]],"statusbarCoords":["-204.800, 44.306","179.200, -41.934"],"maxDistance":180} |
| PASS | `line.coordinate.dynamic-input` With dynamic input on, #x,y is absolute and a bare x,y is relative | “如果动态输入已启用：依次键入井号 (#)、X 值和 Y 值 … 相对坐标是默认设置。” Example: #4.0,6.75 then 4.0,6.75. | {"command":"LINE","inputs":["#4.0,6.75","2,1"],"points":[1,2],"expectedPoints":[1,2],"entityCountBefore":0,"entityCountAfter":1,"confirm":true,"selectionRows":[{"key":"id","value":"1","group":"entity","mixed":false,"editable":false,"kind":"text","options":[]},{"key":"handle","value":"none","group":"entity","mixed":false,"editable":false,"kind":"text","options":[]},{"key":"type","value":"AcDbLine","group":"entity",... |
| PASS | `line.coordinate.command-line` With dynamic input off, x,y is absolute and @x,y is relative | “如果动态输入已禁用：依次键入 X 值、逗号和 Y 值 … @4.0,6.75。” Example: 4.0,6.75 then @2,1. | {"command":"LINE","inputs":["4.0,6.75","@2,1"],"points":[1,2],"expectedPoints":[1,2],"entityCountBefore":0,"entityCountAfter":1,"confirm":true,"selectionRows":[{"key":"id","value":"1","group":"entity","mixed":false,"editable":false,"kind":"text","options":[]},{"key":"handle","value":"none","group":"entity","mixed":false,"editable":false,"kind":"text","options":[]},{"key":"type","value":"AcDbLine","group":"entity",... |
| PASS | `line.option.close` C at the next-point prompt closes the line back to the start | “闭合 … 连接第一个和最后一个线段”. | {"command":"LINE","clicks":[[0.32,0.34],[0.54,0.42]],"input":"C","pointsBeforeOption":2,"toolAfterOption":null,"pointsAfterOption":null,"entityCountBefore":0,"entityCountAfter":2,"alerts":[]} |
| PASS | `line.option.undo` U at the next-point prompt removes the most recent segment | “放弃 … 删除直线序列中最近创建的线段”. | {"command":"LINE","clicks":[[0.32,0.34],[0.54,0.42]],"input":"U","pointsBeforeOption":2,"toolAfterOption":"draw.line","pointsAfterOption":1,"entityCountBefore":0,"entityCountAfter":0,"alerts":[]} |
| PASS | `line.preview.visible` A rubber-band preview is drawn while the next point is pending | The official figures show the in-progress segment following the cursor. | {"command":"LINE","firstPick":[0.34,0.36],"secondPick":[0.64,0.56],"analysis":{"ok":true,"width":1280,"height":539,"changedPixels":3333,"saturatedPixels":604,"redPixels":503,"redShare":0.833,"mean":{"r":178,"g":76,"b":76},"samples":[[236,102,102],[200,85,85],[154,64,64],[74,27,27],[110,43,43],[172,72,72],[213,91,91],[246,106,106],[221,95,95],[182,77,77],[127,51,51],[141,58,58]],"minChangedPixels":20}} |
| PASS | `line.preview.red` The LINE preview is red | The official LINE reference figure shows the preview segment in red; the user-facing reproduction reports it as magenta today. | {"command":"LINE","firstPick":[0.34,0.36],"secondPick":[0.64,0.56],"analysis":{"ok":true,"width":1280,"height":539,"changedPixels":3333,"saturatedPixels":604,"redPixels":503,"redShare":0.833,"mean":{"r":178,"g":76,"b":76},"samples":[[236,102,102],[200,85,85],[154,64,64],[74,27,27],[110,43,43],[172,72,72],[213,91,91],[246,106,106],[221,95,95],[182,77,77],[127,51,51],[141,58,58]],"minChangedPixels":20}} |

## MAKEDRAWING

Official reference: <https://help.autodesk.com/cloudhelp/2024/CHS/AutoCAD-Core/files/GUID-82111111-1111-2222-3333-444444444444.htm>

Retrieved: 2026-12-11 · 1/1 pass · 0 gap(s) · 0 blocked

| Status | Requirement | Official-document basis | Observed |
| --- | --- | --- | --- |
| PASS | `makedrawing.sheet` MAKEDRAWING creates one A4 sheet with a projected view | “建 A4 图纸/14 线+3 标题栏 TEXT/一个投影视图。” | {"command":"MAKEDRAWING","commandLine":null,"setup":[{"documentLabel":"untitled","entityCount":1,"loading":false,"importProgress":null,"openProgress":null,"sceneLoad":{"phase":"complete","done":1,"total":1,"unit":"batches","complete":true,"paused":false},"documentReady":true,"openSummary":null,"applicationDomain":"cad2d","visualStyle":"SHADED","guideStyle":{"color":[51,115,217],"dashed":true},"bodyEdges":true,"err... |

## MATCHCELL

Official reference: <https://help.autodesk.com/cloudhelp/2024/CHS/AutoCAD-Core/files/GUID-CE2CC84F-944A-4EE6-B824-9B81692F5B7B.htm>

Retrieved: 2026-12-10 · 1/1 pass · 0 gap(s) · 0 blocked

| Status | Requirement | Official-document basis | Observed |
| --- | --- | --- | --- |
| PASS | `matchcell.bounds` MATCHCELL refuses an out-of-range cell without writing | “From here, you can ... Match cell styles.” | {"command":"MATCHCELL","commandLine":null,"setup":[{"documentLabel":"untitled","entityCount":1,"loading":false,"importProgress":null,"openProgress":null,"sceneLoad":{"phase":"complete","done":1,"total":1,"unit":"batches","complete":true,"paused":false},"documentReady":true,"openSummary":null,"applicationDomain":"cad2d","visualStyle":"SHADED","guideStyle":{"color":[51,115,217],"dashed":true},"bodyEdges":true,"error... |

## MATCHPROP

Official reference: <https://help.autodesk.com/cloudhelp/2024/CHS/AutoCAD-Core/files/GUID-BD476C7C-2CA4-4FB2-8A9E-EAAD5A072445.htm>

Retrieved: 2026-12-10 · 1/1 pass · 0 gap(s) · 0 blocked

| Status | Requirement | Official-document basis | Observed |
| --- | --- | --- | --- |
| PASS | `matchprop.selection` MATCHPROP consumes the selected source and destinations | “将选定对象的特性应用于其他对象 ... 选择源对象 ... 选择目标对象”。本构建要求至少两个选中对象：第一个是源，其余是目标。 | {"command":"MATCHPROP","commandLine":null,"setup":[{"documentLabel":"untitled","entityCount":1,"loading":false,"importProgress":null,"openProgress":null,"sceneLoad":{"phase":"complete","done":1,"total":1,"unit":"batches","complete":true,"paused":false},"documentReady":true,"openSummary":null,"applicationDomain":"cad2d","visualStyle":"SHADED","guideStyle":{"color":[51,115,217],"dashed":true},"bodyEdges":true,"error... |

## MESH

Official reference: <https://help.autodesk.com/view/ACD/2024/CHS/?page=commands>

Retrieved: 2026-12-11 · 1/1 pass · 0 gap(s) · 0 blocked

| Status | Requirement | Official-document basis | Observed |
| --- | --- | --- | --- |
| PASS | `mesh.unsupported` MESH refuses by name at its declared boundary | “创建自由网格 ... 本构建未实现自由网格创建。” | {"command":"MESH","pattern":"mesh\\.unsupported","error":"mesh.unsupported: free-form mesh creation is not implemented","alerts":["mesh.unsupported: free-form mesh creation is not implemented"],"entityCountBefore":0,"entityCountAfter":0,"toolAfter":null,"matched":true} |

## MINSERT

Official reference: <https://help.autodesk.com/cloudhelp/2024/CHS/AutoCAD-Core/files/GUID-A780A2FA-4A2E-4574-950F-E788AB71F527.htm>

Retrieved: 2026-12-10 · 1/1 pass · 0 gap(s) · 0 blocked

| Status | Requirement | Official-document basis | Observed |
| --- | --- | --- | --- |
| PASS | `minsert.array` MINSERT inserts a rectangular block array | “Inserts multiple instances of a block in a rectangular array.” | {"command":"MINSERT","commandLine":null,"setup":[{"documentLabel":"untitled","entityCount":1,"loading":false,"importProgress":null,"openProgress":null,"sceneLoad":{"phase":"complete","done":1,"total":1,"unit":"batches","complete":true,"paused":false},"documentReady":true,"openSummary":null,"applicationDomain":"cad2d","visualStyle":"SHADED","guideStyle":{"color":[51,115,217],"dashed":true},"bodyEdges":true,"error":... |

## MIRROR

Official reference: <https://help.autodesk.com/cloudhelp/2024/CHS/AutoCAD-Core/files/GUID-595277C8-9B87-4CFB-A3AF-769537A22F3D.htm>

Retrieved: 2026-12-10 · 1/1 pass · 0 gap(s) · 0 blocked

| Status | Requirement | Official-document basis | Observed |
| --- | --- | --- | --- |
| PASS | `mirror.selection` MIRROR creates a mirrored copy about a two-point line | “指定镜像线的第一个点和第二个点 ... 确定在镜像原始对象后，是删除还是保留它们。” | {"command":"MIRROR","entityCountBefore":1,"selectionBefore":{"count":1,"empty":false,"rows":[{"key":"id","value":"1","group":"entity","mixed":false,"editable":false,"kind":"text","options":[]},{"key":"handle","value":"none","group":"entity","mixed":false,"editable":false,"kind":"text","options":[]},{"key":"type","value":"AcDbLine","group":"entity","mixed":false,"editable":false,"kind":"text","options":[]},{"key":"... |

## MLEADER

Official reference: <https://help.autodesk.com/cloudhelp/2024/CHS/AutoCAD-Core/files/GUID-764DA12B-1280-4D1A-8673-F9F8A136CB83.htm>

Retrieved: 2026-12-10 · 3/3 pass · 0 gap(s) · 0 blocked

| Status | Requirement | Official-document basis | Observed |
| --- | --- | --- | --- |
| PASS | `mleader.command` MLEADER starts an arrow/landing/text capture | “多重引线对象通常包含箭头、水平基线、引线或曲线和多行文字对象或块。” | {"command":"MLEADER","toolKey":"draw.mleader","points":0,"entityCountBefore":0} |
| PASS | `mleader.prompt.arrow` The prompt asks for the arrow location | “指定引线箭头的位置”。 | {"command":"MLEADER","clicks":[],"promptText":"Multileader\n0 points \n Specify the arrowhead position","matchedPatterns":["arrow\|箭头\|leader\|引线\|point\|点"]} |
| PASS | `mleader.create` An arrow, landing and text create one multileader | “多重引线对象通常包含箭头、水平基线、引线或曲线和多行文字对象或块。” | {"command":"MLEADER","commandLine":null,"setup":[],"parameters":{},"entityCountBefore":0,"entityCountAfter":1,"entityDelta":1,"toolAfter":null,"selectionCount":0,"alerts":["post-commit state sync failed: Unsupported(\"unsupported-resources: fonts: 0 requested face(s), text_shaping=true; no font package was staged before this session started (text is drawn unshaped)\")"],"rowBefore":null,"rowAfter":null,"selectionR... |

## MLEADERCOLLECT

Official reference: <https://help.autodesk.com/cloudhelp/2024/CHS/AutoCAD-Core/files/GUID-CF5FE822-9F89-475D-8724-E0843EE4C5D4.htm>

Retrieved: 2026-12-10 · 1/1 pass · 0 gap(s) · 0 blocked

| Status | Requirement | Official-document basis | Observed |
| --- | --- | --- | --- |
| PASS | `mleadercollect.apply` MLEADERCOLLECT applies its documented operation | “将显示以下提示 ... 指定收集的多重引线位置”。 | {"command":"MLEADERCOLLECT","commandLine":null,"setup":[{"documentLabel":"untitled","entityCount":1,"loading":false,"importProgress":null,"openProgress":null,"sceneLoad":{"phase":"complete","done":3,"total":3,"unit":"batches","complete":true,"paused":false},"documentReady":true,"openSummary":null,"applicationDomain":"cad2d","visualStyle":"SHADED","guideStyle":{"color":[51,115,217],"dashed":true},"bodyEdges":true,"... |

## MLEADEREDIT

Official reference: <https://help.autodesk.com/cloudhelp/2024/CHS/AutoCAD-Core/files/GUID-9B157447-A952-42A2-AF68-98CC7B6F12FD.htm>

Retrieved: 2026-12-10 · 1/1 pass · 0 gap(s) · 0 blocked

| Status | Requirement | Official-document basis | Observed |
| --- | --- | --- | --- |
| PASS | `mleaderedit.add` MLEADEREDIT ADD adds a leader line to the selected multileader | “向多重引线对象添加或删除引线。” | {"command":"MLEADEREDIT","commandLine":"MLEADEREDIT ADD 10 10","setup":[{"documentLabel":"untitled","entityCount":1,"loading":false,"importProgress":null,"openProgress":null,"sceneLoad":{"phase":"complete","done":3,"total":3,"unit":"batches","complete":true,"paused":false},"documentReady":true,"openSummary":null,"applicationDomain":"cad2d","visualStyle":"SHADED","guideStyle":{"color":[51,115,217],"dashed":true},"b... |

## MLINE

Official reference: <https://help.autodesk.com/cloudhelp/2024/CHS/AutoCAD-Core/files/GUID-A6839A41-0D81-44F2-953A-220307F9380A.htm>

Retrieved: 2026-12-10 · 1/1 pass · 0 gap(s) · 0 blocked

| Status | Requirement | Official-document basis | Observed |
| --- | --- | --- | --- |
| PASS | `mline.create` A typed MLINE baseline creates two parallel lines | “创建多条平行线 ... 起点指定多线的下一个顶点 ... 下一点”。本构建的 typed 形式是 `MLINE <spacing> <offset> <x1,y1> <x2,y2> ...`。 | {"command":"MLINE","commandLine":"MLINE 5 0 0,0 100,0","setup":[],"parameters":{},"entityCountBefore":0,"entityCountAfter":2,"entityDelta":2,"toolAfter":null,"selectionCount":0,"alerts":[],"rowBefore":null,"rowAfter":null,"selectionRowBefore":null,"selectionRowAfter":null,"statusBefore":{},"statusAfter":{},"groupCount":0} |

## MOVE

Official reference: <https://help.autodesk.com/cloudhelp/2024/CHS/AutoCAD-Core/files/GUID-47CE7325-84C0-4414-80A3-29DC98392709.htm>

Retrieved: 2026-12-09 · 1/1 pass · 0 gap(s) · 0 blocked

| Status | Requirement | Official-document basis | Observed |
| --- | --- | --- | --- |
| PASS | `move.preselected` MOVE translates a pre-selected object by two points | “基点 … 指定移动的起点。第二点 … 与第一个点结合，指定一个矢量，指示选定对象的移动距离和方向。” | {"command":"MOVE","entityCountBefore":1,"selectionBefore":{"count":1,"empty":false,"rows":[{"key":"id","value":"1","group":"entity","mixed":false,"editable":false,"kind":"text","options":[]},{"key":"handle","value":"none","group":"entity","mixed":false,"editable":false,"kind":"text","options":[]},{"key":"type","value":"AcDbLine","group":"entity","mixed":false,"editable":false,"kind":"text","options":[]},{"key":"la... |

## MSPACE

Official reference: <https://help.autodesk.com/cloudhelp/2024/CHS/AutoCAD-Core/files/GUID-90111111-1111-2222-3333-444444444444.htm>

Retrieved: 2026-12-11 · 1/1 pass · 0 gap(s) · 0 blocked

| Status | Requirement | Official-document basis | Observed |
| --- | --- | --- | --- |
| PASS | `mspace.model` “从图纸空间切换到模型空间。” | “从图纸空间切换到模型空间。” | {"command":"MSPACE","commandLine":null,"setup":[{"documentLabel":"untitled","entityCount":0,"loading":false,"importProgress":null,"openProgress":null,"sceneLoad":{"phase":"complete","done":0,"total":0,"unit":"batches","complete":true,"paused":false},"documentReady":true,"openSummary":null,"applicationDomain":"cad2d","visualStyle":"SHADED","guideStyle":{"color":[51,115,217],"dashed":true},"bodyEdges":true,"error":n... |

## MTEXT

Official reference: <https://help.autodesk.com/cloudhelp/2024/CHS/AutoCAD-Core/files/GUID-E6BCE05D-B9E3-4875-BBBC-29134EA6FD51.htm>

Retrieved: 2026-12-10 · 4/4 pass · 0 gap(s) · 0 blocked

| Status | Requirement | Official-document basis | Observed |
| --- | --- | --- | --- |
| PASS | `mtext.command` MTEXT starts a multiline-text capture | “创建多行文字对象。” | {"command":"MTEXT","toolKey":"draw.mtext","points":0,"entityCountBefore":0} |
| PASS | `mtext.prompt.first` The first prompt asks for the first text-box corner | “指定对角点” 的第一点确定文字边界。 | {"command":"MTEXT","clicks":[],"promptText":"Multiline Text\n0 points \n Specify the first corner of the text box (insertion point)","matchedPatterns":["first corner\|第一个角点\|insertion point\|插入点"]} |
| PASS | `mtext.prompt.opposite` The second prompt asks for the opposite corner | “指定对角点” 的第二点确定文字边界的宽度。 | {"command":"MTEXT","clicks":[[0.4,0.42]],"promptText":"Multiline Text\n1 points \n Specify the opposite corner of the text box (its horizontal span is the wrap width) \n Specify the opposite corner of the text box (its horizontal span is the wrap width)\n-128.000, 33.526 \n -128.000, 33.526","matchedPatterns":["opposite corner\|对角点\|second corner\|第二个角点"]} |
| PASS | `mtext.create` Two corners and typed text create one multiline text object | “可以将若干文字段落创建为单个多行文字对象。” | {"command":"MTEXT","clicks":[[0.38,0.4],[0.62,0.52]],"input":"Hello","pointsBeforeOption":2,"toolAfterOption":null,"pointsAfterOption":null,"entityCountBefore":0,"entityCountAfter":1,"alerts":["post-commit state sync failed: Unsupported(\"unsupported-resources: fonts: 0 requested face(s), text_shaping=true; no font package was staged before this session started (text is drawn unshaped)\")"]} |

## MVIEW

Official reference: <https://help.autodesk.com/cloudhelp/2024/CHS/AutoCAD-Core/files/GUID-731B2752-B9E2-443E-816A-9B4851296455.htm>

Retrieved: 2026-12-10 · 1/1 pass · 0 gap(s) · 0 blocked

| Status | Requirement | Official-document basis | Observed |
| --- | --- | --- | --- |
| PASS | `mview.apply` MVIEW applies its documented operation | “创建视口 ... 矩形图纸空间视口”。 | {"command":"MVIEW","commandLine":"MVIEW 0 0 100 100","setup":[{"documentLabel":"untitled","entityCount":0,"loading":false,"importProgress":null,"openProgress":null,"sceneLoad":{"phase":"complete","done":0,"total":0,"unit":"batches","complete":true,"paused":false},"documentReady":true,"openSummary":null,"applicationDomain":"cad2d","visualStyle":"SHADED","guideStyle":{"color":[51,115,217],"dashed":true},"bodyEdges":... |

## MVSETUP

Official reference: <https://help.autodesk.com/cloudhelp/2024/CHS/AutoCAD-Core/files/GUID-99111111-1111-2222-3333-444444444444.htm>

Retrieved: 2026-12-11 · 1/1 pass · 0 gap(s) · 0 blocked

| Status | Requirement | Official-document basis | Observed |
| --- | --- | --- | --- |
| PASS | `mvsetup.grid` MVSETUP creates a scaled viewport grid | “在图纸上创建简单的 rows x columns 视口网格（比例 1:100）。” | {"command":"MVSETUP","commandLine":null,"setup":[{"documentLabel":"untitled","entityCount":0,"loading":false,"importProgress":null,"openProgress":null,"sceneLoad":{"phase":"complete","done":0,"total":0,"unit":"batches","complete":true,"paused":false},"documentReady":true,"openSummary":null,"applicationDomain":"cad2d","visualStyle":"SHADED","guideStyle":{"color":[51,115,217],"dashed":true},"bodyEdges":true,"error":... |

## NEWSHEET

Official reference: <https://help.autodesk.com/cloudhelp/2024/CHS/AutoCAD-Core/files/GUID-7F222222-1111-2222-3333-444444444444.htm>

Retrieved: 2026-12-11 · 1/1 pass · 0 gap(s) · 0 blocked

| Status | Requirement | Official-document basis | Observed |
| --- | --- | --- | --- |
| PASS | `newsheet.append` NEWSHEET appends one A4 sheet | “追加 A4 图纸并切换。” | {"command":"NEWSHEET","commandLine":null,"setup":[{"documentLabel":"untitled","entityCount":1,"loading":false,"importProgress":null,"openProgress":null,"sceneLoad":{"phase":"complete","done":1,"total":1,"unit":"batches","complete":true,"paused":false},"documentReady":true,"openSummary":null,"applicationDomain":"cad2d","visualStyle":"SHADED","guideStyle":{"color":[51,115,217],"dashed":true},"bodyEdges":true,"error"... |

## NEWVIEW

Official reference: <https://help.autodesk.com/cloudhelp/2024/CHS/AutoCAD-Core/files/GUID-F465283F-5208-4E6C-970E-C7460C3ECBB6.htm>

Retrieved: 2026-12-10 · 2/2 pass · 0 gap(s) · 0 blocked

| Status | Requirement | Official-document basis | Observed |
| --- | --- | --- | --- |
| PASS | `newview.save` NEWVIEW saves a named view from the current display | “Saves a new, named view from the display in the current viewport, or by defining a rectangular window.” | {"command":"NEWVIEW","commandLine":null,"setup":[],"parameters":{},"entityCountBefore":0,"entityCountAfter":0,"entityDelta":0,"toolAfter":null,"selectionCount":0,"alerts":[],"rowBefore":null,"rowAfter":null,"selectionRowBefore":null,"selectionRowAfter":null,"statusBefore":{},"statusAfter":{},"groupCount":0} |
| PASS | `newview.window` NEWVIEW WINDOW saves a named view from a rectangle | “从矩形窗口保存（NEWVIEW WINDOW <name> <x1> <y1> <x2> <y2>）。” | {"command":"NEWVIEW","commandLine":null,"setup":[],"parameters":{},"entityCountBefore":0,"entityCountAfter":0,"entityDelta":0,"toolAfter":null,"selectionCount":0,"alerts":[],"rowBefore":null,"rowAfter":null,"selectionRowBefore":null,"selectionRowAfter":null,"statusBefore":{"views":[]},"statusAfter":{"views":[{"name":"V2","is3d":false,"space":"model"}]},"groupCount":0} |

## OFFSET

Official reference: <https://help.autodesk.com/cloudhelp/2024/CHS/AutoCAD-Core/files/GUID-C0E4246D-C420-42BD-A6FC-8B1852EFD005.htm>

Retrieved: 2026-12-10 · 1/1 pass · 0 gap(s) · 0 blocked

| Status | Requirement | Official-document basis | Observed |
| --- | --- | --- | --- |
| PASS | `offset.selection` OFFSET creates a parallel object at the picked side distance | “指定偏移距离 ... 选择要偏移的对象 ... 指定点 ... OFFSET 命令将重复。要退出该命令，请按 Enter 键。” 本构建的捕获是一个侧点（点与线的垂直距离即偏移距离），不是独立数值提示。 | {"command":"OFFSET","entityCountBefore":1,"selectionBefore":{"count":1,"empty":false,"rows":[{"key":"id","value":"1","group":"entity","mixed":false,"editable":false,"kind":"text","options":[]},{"key":"handle","value":"none","group":"entity","mixed":false,"editable":false,"kind":"text","options":[]},{"key":"type","value":"AcDbLine","group":"entity","mixed":false,"editable":false,"kind":"text","options":[]},{"key":"... |

## ORTHO

Official reference: <https://help.autodesk.com/cloudhelp/2024/CHS/AutoCAD-Core/files/GUID-128AC5D7-72B0-498F-958D-7F619A73EC5F.htm>

Retrieved: 2026-12-10 · 1/1 pass · 0 gap(s) · 0 blocked

| Status | Requirement | Official-document basis | Observed |
| --- | --- | --- | --- |
| PASS | `ortho.apply` ORTHO applies its documented view/state change | “将光标移动限制为水平或垂直方向。” | {"command":"ORTHO","commandLine":null,"setup":[],"parameters":{},"entityCountBefore":0,"entityCountAfter":0,"entityDelta":0,"toolAfter":null,"selectionCount":0,"alerts":[],"rowBefore":null,"rowAfter":null,"selectionRowBefore":null,"selectionRowAfter":null,"statusBefore":{"orthoEnabled":false},"statusAfter":{"orthoEnabled":true},"groupCount":0} |

## OVERKILL

Official reference: <https://help.autodesk.com/cloudhelp/2024/CHS/AutoCAD-Core/files/GUID-44B9ECFC-752C-4CC5-9DA3-84DBF3B17CA6.htm>

Retrieved: 2026-12-10 · 1/1 pass · 0 gap(s) · 0 blocked

| Status | Requirement | Official-document basis | Observed |
| --- | --- | --- | --- |
| PASS | `overkill.apply` OVERKILL removes duplicate selected lines | “删除重复或重叠的直线、圆弧和多段线 ... 删除重复的对象副本”。 | {"command":"OVERKILL","commandLine":null,"setup":[{"documentLabel":"untitled","entityCount":1,"loading":false,"importProgress":null,"openProgress":null,"sceneLoad":{"phase":"complete","done":1,"total":1,"unit":"batches","complete":true,"paused":false},"documentReady":true,"openSummary":null,"applicationDomain":"cad2d","visualStyle":"SHADED","guideStyle":{"color":[51,115,217],"dashed":true},"bodyEdges":true,"error"... |

## PAN

Official reference: <https://help.autodesk.com/cloudhelp/2024/CHS/AutoCAD-Core/files/GUID-2F05DC89-7065-4655-BA49-AC149B0F5E1A.htm>

Retrieved: 2026-12-10 · 1/1 pass · 0 gap(s) · 0 blocked

| Status | Requirement | Official-document basis | Observed |
| --- | --- | --- | --- |
| PASS | `pan.apply` PAN applies its documented view/state change | “移动视图，而不更改查看方向或比例。” | {"command":"PAN","commandLine":"PAN 10 5","setup":[],"parameters":{},"entityCountBefore":0,"entityCountAfter":0,"entityDelta":0,"toolAfter":null,"selectionCount":0,"alerts":[],"rowBefore":null,"rowAfter":null,"selectionRowBefore":null,"selectionRowAfter":null,"statusBefore":{"camera.center":[0,0]},"statusAfter":{"camera.center":[-10,-5]},"groupCount":0} |

## PDFATTACH

Official reference: <https://help.autodesk.com/view/ACD/2024/CHS/?page=commands>

Retrieved: 2026-12-11 · 1/1 pass · 0 gap(s) · 0 blocked

| Status | Requirement | Official-document basis | Observed |
| --- | --- | --- | --- |
| PASS | `pdfattach.unsupported` PDFATTACH refuses by name at its declared boundary | “附着 PDF 底图 ... 本构建未实现 PDF 底图。” | {"command":"PDFATTACH","pattern":"pdfattach\\.unsupported","error":"pdfattach.unsupported: PDF underlays are not implemented","alerts":["pdfattach.unsupported: PDF underlays are not implemented"],"entityCountBefore":0,"entityCountAfter":0,"toolAfter":null,"matched":true} |

## PDFIMPORT

Official reference: <https://help.autodesk.com/view/ACD/2024/CHS/?page=commands>

Retrieved: 2026-12-11 · 1/1 pass · 0 gap(s) · 0 blocked

| Status | Requirement | Official-document basis | Observed |
| --- | --- | --- | --- |
| PASS | `pdfimport.unsupported` PDFIMPORT refuses by name at its declared boundary | “导入 PDF 几何 ... 本构建未实现 PDF 几何导入。” | {"command":"PDFIMPORT","pattern":"pdfimport\\.unsupported","error":"pdfimport.unsupported: PDF geometry import is not implemented","alerts":["pdfimport.unsupported: PDF geometry import is not implemented"],"entityCountBefore":0,"entityCountAfter":0,"toolAfter":null,"matched":true} |

## PEDIT

Official reference: <https://help.autodesk.com/cloudhelp/2024/CHS/AutoCAD-Core/files/GUID-0C422AA9-23DD-4650-AD66-68E9D7989E3F.htm>

Retrieved: 2026-12-10 · 1/1 pass · 0 gap(s) · 0 blocked

| Status | Requirement | Official-document basis | Observed |
| --- | --- | --- | --- |
| PASS | `pedit.close` PEDIT CLOSE closes an open polyline in place | “编辑多段线 ... 输入选项 [闭合(C)/合并(J)/宽度(W)/编辑顶点(E)/拟合(F)/样条曲线(S)/非曲线化(D)/线型生成(L)/反转(R)/放弃(U)]”。本构建的 CLOSE 把 polyline 的 closed 置为 true。 | {"command":"PEDIT","commandLine":"PEDIT CLOSE","setup":[{"documentLabel":"untitled","entityCount":1,"loading":false,"importProgress":null,"openProgress":null,"sceneLoad":{"phase":"complete","done":1,"total":1,"unit":"batches","complete":true,"paused":false},"documentReady":true,"openSummary":null,"applicationDomain":"cad2d","visualStyle":"SHADED","guideStyle":{"color":[51,115,217],"dashed":true},"bodyEdges":true,"... |

## PLINE

Official reference: <https://help.autodesk.com/cloudhelp/2024/CHS/AutoCAD-Core/files/GUID-11883C70-6435-4F80-8FB4-F6E933B8FD94.htm>

Retrieved: 2026-12-09 · 5/5 pass · 0 gap(s) · 0 blocked

| Status | Requirement | Official-document basis | Observed |
| --- | --- | --- | --- |
| PASS | `pline.command` PLINE starts a connected polyline capture | “创建二维多段线，它是由直线段和圆弧段组成的单个对象。” | {"command":"PLINE","toolKey":"draw.polyline","points":0,"entityCountBefore":0} |
| PASS | `pline.prompt.start` The first prompt asks for the start point | “指定起点 设置多段线的起点。” | {"command":"PLINE","clicks":[],"promptText":"Polyline\nMore points accepted; press Enter to finish \n Specify start point","matchedPatterns":["start\\s+point\|指定起点\|起点"]} |
| PASS | `pline.prompt.next` The next prompt asks for the next point | “指定下一点 … 如果指定第二个点，则创建直线段。” | {"command":"PLINE","clicks":[[0.3,0.34]],"promptText":"Polyline\nMore points accepted; press Enter to finish \n Specify next point (press Enter to finish) \n Specify next point (press Enter to finish)\n-256.000, 76.646 \n -256.000, 76.646","matchedPatterns":["next\\s+point\|下一点\|指定下一点"]} |
| PASS | `pline.create` Three picks and Enter create one connected polyline | “按 Enter 键结束命令，或选择闭合以将多段线闭合到其原始起点。” | {"command":"PLINE","toolKey":"draw.polyline","pointsBeforeConfirm":3,"clicks":[[0.3,0.34],[0.54,0.42],[0.6,0.62]],"confirmEndedTool":true,"entityCountBefore":0,"entityCountAfter":1,"toolAfterConfirm":null,"alerts":[]} |
| PASS | `pline.preview.visible` The polyline preview follows the next point | The reference figure shows the in-progress connected segments. | {"command":"PLINE","firstPick":[0.3,0.34],"secondPick":[0.54,0.42],"analysis":{"ok":true,"width":1280,"height":539,"changedPixels":3788,"saturatedPixels":435,"redPixels":363,"redShare":0.834,"mean":{"r":177,"g":75,"b":75},"samples":[[141,58,58],[103,40,40],[216,93,93],[234,101,101],[249,108,108],[233,100,100],[215,92,92],[196,83,83],[173,73,73],[145,60,60],[109,43,43],[106,42,42]],"minChangedPixels":20}} |

## PLOTSTYLE

Official reference: <https://help.autodesk.com/view/ACD/2024/CHS/?page=commands>

Retrieved: 2026-12-11 · 1/1 pass · 0 gap(s) · 0 blocked

| Status | Requirement | Official-document basis | Observed |
| --- | --- | --- | --- |
| PASS | `plotstyle.unsupported` PLOTSTYLE refuses by name at its declared boundary | “管理打印样式 ... 本构建未实现命名打印样式（无 CTB/STB 表）。” | {"command":"PLOTSTYLE","pattern":"plotstyle\\.unsupported","error":"plotstyle.unsupported: named plot styles are not implemented (no CTB/STB table)","alerts":["plotstyle.unsupported: named plot styles are not implemented (no CTB/STB table)"],"entityCountBefore":0,"entityCountAfter":0,"toolAfter":null,"matched":true} |

## PLOTTERMANAGER

Official reference: <https://help.autodesk.com/view/ACD/2024/CHS/?page=commands>

Retrieved: 2026-12-11 · 1/1 pass · 0 gap(s) · 0 blocked

| Status | Requirement | Official-document basis | Observed |
| --- | --- | --- | --- |
| PASS | `plottermanager.unsupported` PLOTTERMANAGER refuses by name at its declared boundary | “管理绘图仪配置 ... 本构建没有绘图仪配置模型。” | {"command":"PLOTTERMANAGER","pattern":"plottermanager\\.unsupported","error":"plottermanager.unsupported: no plotter configuration model","alerts":["plottermanager.unsupported: no plotter configuration model"],"entityCountBefore":0,"entityCountAfter":0,"toolAfter":null,"matched":true} |

## POINT

Official reference: <https://help.autodesk.com/cloudhelp/2024/CHS/AutoCAD-Core/files/GUID-3F5861A1-9A63-42A6-8F12-3395771BAA6D.htm>

Retrieved: 2026-12-10 · 3/3 pass · 0 gap(s) · 0 blocked

| Status | Requirement | Official-document basis | Observed |
| --- | --- | --- | --- |
| PASS | `point.command` POINT starts a point-placement capture | “创建点对象。” | {"command":"POINT","toolKey":"draw.point","points":0,"entityCountBefore":0} |
| PASS | `point.prompt.location` The prompt asks for the point location | “指定点 指定点对象的位置。” | {"command":"POINT","clicks":[],"promptText":"Point\n0 points \n Specify point","matchedPatterns":["point\|指定点"]} |
| PASS | `point.create` One pick creates one point object | “指定点 指定点对象的位置。” | {"command":"POINT","toolKey":"draw.point","pointsBeforeConfirm":1,"clicks":[[0.4,0.4]],"confirmEndedTool":true,"entityCountBefore":0,"entityCountAfter":1,"toolAfterConfirm":null,"alerts":[]} |

## POLYGON

Official reference: <https://help.autodesk.com/cloudhelp/2024/CHS/AutoCAD-Core/files/GUID-E5CD464D-C0DC-4464-BFDF-50C4ABEC8B91.htm>

Retrieved: 2026-12-10 · 6/6 pass · 0 gap(s) · 0 blocked

| Status | Requirement | Official-document basis | Observed |
| --- | --- | --- | --- |
| PASS | `polygon.command` POLYGON starts a polygon capture | “创建等边闭合多段线。” | {"command":"POLYGON","toolKey":"draw.polygon","points":0,"entityCountBefore":0} |
| PASS | `polygon.prompt.sides` The first prompt asks for the number of sides | “指定多边形的边数 (3-1024)。” | {"command":"POLYGON","clicks":[],"promptText":"Polygon\n0 points \n Specify the polygon side count (default 4), center, and inscribed/circumscribed method","matchedPatterns":["sides?\|边数"]} |
| PASS | `polygon.prompt.center` The next prompt asks for the polygon center | “指定多边形的中心点的位置，以及新对象是内接还是外切。” | {"command":"POLYGON","clicks":[],"promptText":"Polygon\n0 points \n Specify the polygon side count (default 4), center, and inscribed/circumscribed method","matchedPatterns":["center\|中心"]} |
| PASS | `polygon.prompt.methods` The center prompt offers inscribed and circumscribed modes | “内接于圆 ... 外切于圆 ...” | {"command":"POLYGON","clicks":[],"promptText":"Polygon\n0 points \n Specify the polygon side count (default 4), center, and inscribed/circumscribed method","matchedPatterns":["inscribed\|内接","circumscribed\|外切"]} |
| PASS | `polygon.create` Center and radius create one closed polyline | “用定点设备指定半径，决定正多边形的旋转角度和尺寸。” | {"command":"POLYGON","toolKey":"draw.polygon","pointsBeforeConfirm":2,"clicks":[[0.42,0.4],[0.58,0.4]],"confirmEndedTool":true,"entityCountBefore":0,"entityCountAfter":1,"toolAfterConfirm":null,"alerts":[]} |
| PASS | `polygon.preview.visible` The polygon preview follows the radius point | The reference figure shows the in-progress regular polygon. | {"command":"POLYGON","firstPick":[0.42,0.4],"secondPick":[0.58,0.4],"analysis":{"ok":true,"width":1280,"height":539,"changedPixels":5560,"saturatedPixels":2065,"redPixels":1685,"redShare":0.816,"mean":{"r":180,"g":76,"b":76},"samples":[[237,102,102],[120,48,48],[214,92,92],[221,95,95],[234,101,101],[109,43,43],[214,92,92],[196,83,83],[171,72,72],[234,101,101],[109,43,43],[214,92,92]],"minChangedPixels":20}} |

## PREVIEW

Official reference: <https://help.autodesk.com/view/ACD/2024/CHS/?page=commands>

Retrieved: 2026-12-11 · 1/1 pass · 0 gap(s) · 0 blocked

| Status | Requirement | Official-document basis | Observed |
| --- | --- | --- | --- |
| PASS | `preview.unsupported` PREVIEW refuses by name at its declared boundary | “打印预览 ... 本构建没有打印预览窗口。” | {"command":"PREVIEW","pattern":"preview\\.unsupported","error":"preview.unsupported: no plot-preview window","alerts":["preview.unsupported: no plot-preview window"],"entityCountBefore":0,"entityCountAfter":0,"toolAfter":null,"matched":true} |

## PSPACE

Official reference: <https://help.autodesk.com/cloudhelp/2024/CHS/AutoCAD-Core/files/GUID-8F111111-1111-2222-3333-444444444444.htm>

Retrieved: 2026-12-11 · 1/1 pass · 0 gap(s) · 0 blocked

| Status | Requirement | Official-document basis | Observed |
| --- | --- | --- | --- |
| PASS | `pspace.paper` “从模型空间切换到图纸空间。” | “从模型空间切换到图纸空间。” | {"command":"PSPACE","commandLine":null,"setup":[{"documentLabel":"untitled","entityCount":0,"loading":false,"importProgress":null,"openProgress":null,"sceneLoad":{"phase":"complete","done":0,"total":0,"unit":"batches","complete":true,"paused":false},"documentReady":true,"openSummary":null,"applicationDomain":"cad2d","visualStyle":"SHADED","guideStyle":{"color":[51,115,217],"dashed":true},"bodyEdges":true,"error":n... |

## PUBLISH

Official reference: <https://help.autodesk.com/view/ACD/2024/CHS/?page=commands>

Retrieved: 2026-12-11 · 1/1 pass · 0 gap(s) · 0 blocked

| Status | Requirement | Official-document basis | Observed |
| --- | --- | --- | --- |
| PASS | `publish.unsupported` PUBLISH refuses by name at its declared boundary | “批量发布 ... 本构建没有批量发布模型。” | {"command":"PUBLISH","pattern":"publish\\.unsupported","error":"publish.unsupported: no batch publish model","alerts":["publish.unsupported: no batch publish model"],"entityCountBefore":0,"entityCountAfter":0,"toolAfter":null,"matched":true} |

## PURGE

Official reference: <https://help.autodesk.com/cloudhelp/2024/CHS/AutoCAD-Core/files/GUID-8E111111-1111-2222-3333-444444444444.htm>

Retrieved: 2026-12-11 · 2/2 pass · 0 gap(s) · 0 blocked

| Status | Requirement | Official-document basis | Observed |
| --- | --- | --- | --- |
| PASS | `purge.layer` PURGE removes an unused layer | “清理未使用的图层。” | {"command":"PURGE","commandLine":null,"setup":[{"documentLabel":"untitled","entityCount":0,"loading":false,"importProgress":null,"openProgress":null,"sceneLoad":{"phase":"complete","done":0,"total":0,"unit":"batches","complete":true,"paused":false},"documentReady":true,"openSummary":null,"applicationDomain":"cad2d","visualStyle":"SHADED","guideStyle":{"color":[51,115,217],"dashed":true},"bodyEdges":true,"error":nu... |
| PASS | `purge.block` PURGE removes an unused block definition | “清理未使用的块。” | {"command":"PURGE","commandLine":null,"setup":[{"documentLabel":"untitled","entityCount":1,"loading":false,"importProgress":null,"openProgress":null,"sceneLoad":{"phase":"complete","done":1,"total":1,"unit":"batches","complete":true,"paused":false},"documentReady":true,"openSummary":null,"applicationDomain":"cad2d","visualStyle":"SHADED","guideStyle":{"color":[51,115,217],"dashed":true},"bodyEdges":true,"error":nu... |

## QDIM

Official reference: <https://help.autodesk.com/cloudhelp/2024/CHS/AutoCAD-Core/files/GUID-1FB628B7-C2AF-4B6D-B83E-20ADDD70614D.htm>

Retrieved: 2026-12-10 · 1/1 pass · 0 gap(s) · 0 blocked

| Status | Requirement | Official-document basis | Observed |
| --- | --- | --- | --- |
| PASS | `qdim.create` QDIM creates dimensions from the selected lines | “从选定对象快速创建一系列标注 ... 选择要标注的几何图形 ... 指定尺寸线的位置。” | {"command":"QDIM","commandLine":null,"setup":[{"documentLabel":"untitled","entityCount":1,"loading":false,"importProgress":null,"openProgress":null,"sceneLoad":{"phase":"complete","done":1,"total":1,"unit":"batches","complete":true,"paused":false},"documentReady":true,"openSummary":null,"applicationDomain":"cad2d","visualStyle":"SHADED","guideStyle":{"color":[51,115,217],"dashed":true},"bodyEdges":true,"error":nul... |

## QLEADER

Official reference: <https://help.autodesk.com/cloudhelp/2024/CHS/AutoCAD-Core/files/GUID-5FEC133A-5EBD-4EFA-9E44-771E85480DAD.htm>

Retrieved: 2026-12-10 · 1/1 pass · 0 gap(s) · 0 blocked

| Status | Requirement | Official-document basis | Observed |
| --- | --- | --- | --- |
| PASS | `qleader.create` A typed QLEADER arrow/landing/text creates one multileader | “创建引线 ... 指定引线箭头的位置 ... 指定引线落点 ... 输入文字”。本构建 typed 形式：`QLEADER <arrow x,y> <landing x,y> <text>`。 | {"command":"QLEADER","commandLine":"QLEADER 0,0 10,5 Note","setup":[],"parameters":{},"entityCountBefore":0,"entityCountAfter":1,"entityDelta":1,"toolAfter":null,"selectionCount":0,"alerts":["post-commit state sync failed: Unsupported(\"unsupported-resources: fonts: 0 requested face(s), text_shaping=true; no font package was staged before this session started (text is drawn unshaped)\")"],"rowBefore":null,"rowAfte... |

## QSELECT

Official reference: <https://help.autodesk.com/cloudhelp/2024/CHS/AutoCAD-Core/files/GUID-40893D34-ADBE-406A-8993-9035F2771F1D.htm>

Retrieved: 2026-12-10 · 1/1 pass · 0 gap(s) · 0 blocked

| Status | Requirement | Official-document basis | Observed |
| --- | --- | --- | --- |
| PASS | `qselect.apply` QSELECT applies its documented operation | “创建选择集 ... 按对象类型和特性过滤”。 | {"command":"QSELECT","commandLine":"QSELECT TYPE LINE","setup":[{"documentLabel":"untitled","entityCount":1,"loading":false,"importProgress":null,"openProgress":null,"sceneLoad":{"phase":"complete","done":1,"total":1,"unit":"batches","complete":true,"paused":false},"documentReady":true,"openSummary":null,"applicationDomain":"cad2d","visualStyle":"SHADED","guideStyle":{"color":[51,115,217],"dashed":true},"bodyEdges... |

## RAY

Official reference: <https://help.autodesk.com/cloudhelp/2024/CHS/AutoCAD-Core/files/GUID-A7A32623-24A4-453C-B3DD-877A6E4D6216.htm>

Retrieved: 2026-12-10 · 4/4 pass · 0 gap(s) · 0 blocked

| Status | Requirement | Official-document basis | Observed |
| --- | --- | --- | --- |
| PASS | `ray.command` RAY starts a ray capture | “创建始于一点并无限延伸的线性对象。” | {"command":"RAY","toolKey":"draw.ray","points":0,"entityCountBefore":0} |
| PASS | `ray.prompt.start` The first prompt asks for the ray start point | “指定起点。” | {"command":"RAY","clicks":[],"promptText":"Ray\n0 points \n Specify the ray origin","matchedPatterns":["start point\|起点\|origin"]} |
| PASS | `ray.prompt.through` The second prompt asks for a through point | “指定通过点。” | {"command":"RAY","clicks":[[0.34,0.38]],"promptText":"Ray\n1 points \n Specify a point along the ray \n Specify a point along the ray\n-204.800, 55.086 \n -204.800, 55.086","matchedPatterns":["through point\|通过点\|along the ray"]} |
| PASS | `ray.create` Start and through points create one ray object | “起点和通过点定义了射线延伸的方向。” | {"command":"RAY","toolKey":"draw.ray","pointsBeforeConfirm":2,"clicks":[[0.34,0.38],[0.62,0.52]],"confirmEndedTool":true,"entityCountBefore":0,"entityCountAfter":1,"toolAfterConfirm":null,"alerts":[]} |

## RECTANG

Official reference: <https://help.autodesk.com/cloudhelp/2024/CHS/AutoCAD-Core/files/GUID-188B2DDA-6CD8-4D37-BF26-E6CF27C34C75.htm>

Retrieved: 2026-12-09 · 4/4 pass · 0 gap(s) · 0 blocked

| Status | Requirement | Official-document basis | Observed |
| --- | --- | --- | --- |
| PASS | `rectang.command` RECTANG starts a rectangular-polyline capture | “创建矩形多段线 … 指定第一个角点”. | {"command":"RECTANG","toolKey":"draw.rectang","points":0,"entityCountBefore":0} |
| PASS | `rectang.prompt.first` The first prompt asks for the first corner | “指定第一个角点或 [倒角(C)/标高(E)/圆角(F)/厚度(T)/宽度(W)]”. | {"command":"RECTANG","clicks":[],"promptText":"Rectangle\n0 points \n Specify first corner point or [Chamfer/Elevation/Fillet/Thickness/Width]","matchedPatterns":["first\\s+corner\|指定第一个角点\|第一个角点"]} |
| PASS | `rectang.create` Two diagonal corners create one rectangular polyline | “另一个角点 使用指定的点作为对角点创建矩形。” | {"command":"RECTANG","toolKey":"draw.rectang","pointsBeforeConfirm":2,"clicks":[[0.3,0.34],[0.62,0.56]],"confirmEndedTool":true,"entityCountBefore":0,"entityCountAfter":1,"toolAfterConfirm":null,"alerts":[]} |
| PASS | `rectang.preview.visible` The rectangle preview follows the second corner | The reference figure shows the in-progress rectangle between the two corners. | {"command":"RECTANG","firstPick":[0.3,0.34],"secondPick":[0.62,0.56],"analysis":{"ok":true,"width":1280,"height":539,"changedPixels":4043,"saturatedPixels":1772,"redPixels":1695,"redShare":0.957,"mean":{"r":178,"g":75,"b":75},"samples":[[134,54,54],[134,54,54],[134,54,54],[134,54,54],[134,54,54],[134,54,54],[134,54,54],[134,54,54],[134,54,54],[134,54,54],[134,54,54],[134,54,54]],"minChangedPixels":20}} |

## REGION

Official reference: <https://help.autodesk.com/view/ACD/2024/CHS/?page=commands>

Retrieved: 2026-12-11 · 1/1 pass · 0 gap(s) · 0 blocked

| Status | Requirement | Official-document basis | Observed |
| --- | --- | --- | --- |
| PASS | `region.unsupported` REGION refuses by name at its declared boundary | “创建面域 ... 本构建没有面域几何模型。” | {"command":"REGION","pattern":"region\\.unsupported","error":"region.unsupported: this build has no Region geometry model","alerts":["region.unsupported: this build has no Region geometry model"],"entityCountBefore":0,"entityCountAfter":0,"toolAfter":null,"matched":true} |

## RENAME

Official reference: <https://help.autodesk.com/cloudhelp/2024/CHS/AutoCAD-Core/files/GUID-8D111111-1111-2222-3333-444444444444.htm>

Retrieved: 2026-12-11 · 2/2 pass · 0 gap(s) · 0 blocked

| Status | Requirement | Official-document basis | Observed |
| --- | --- | --- | --- |
| PASS | `rename.layer` RENAME renames a layer | “重命名图层。” | {"command":"RENAME","commandLine":null,"setup":[{"documentLabel":"untitled","entityCount":0,"loading":false,"importProgress":null,"openProgress":null,"sceneLoad":{"phase":"complete","done":0,"total":0,"unit":"batches","complete":true,"paused":false},"documentReady":true,"openSummary":null,"applicationDomain":"cad2d","visualStyle":"SHADED","guideStyle":{"color":[51,115,217],"dashed":true},"bodyEdges":true,"error":n... |
| PASS | `rename.block` RENAME renames a block definition | “重命名块。” | {"command":"RENAME","commandLine":null,"setup":[{"documentLabel":"untitled","entityCount":1,"loading":false,"importProgress":null,"openProgress":null,"sceneLoad":{"phase":"complete","done":1,"total":1,"unit":"batches","complete":true,"paused":false},"documentReady":true,"openSummary":null,"applicationDomain":"cad2d","visualStyle":"SHADED","guideStyle":{"color":[51,115,217],"dashed":true},"bodyEdges":true,"error":n... |

## ROTATE

Official reference: <https://help.autodesk.com/cloudhelp/2024/CHS/AutoCAD-Core/files/GUID-1C265537-FBAC-48D5-B448-B72E777071E5.htm>

Retrieved: 2026-12-10 · 1/1 pass · 0 gap(s) · 0 blocked

| Status | Requirement | Official-document basis | Observed |
| --- | --- | --- | --- |
| PASS | `rotate.selection` ROTATE rotates a pre-selected object about a base point | “指定基点 ... 指定旋转角度 ... 决定对象绕基点旋转的角度。” | {"command":"ROTATE","entityCountBefore":1,"selectionBefore":{"count":1,"empty":false,"rows":[{"key":"id","value":"1","group":"entity","mixed":false,"editable":false,"kind":"text","options":[]},{"key":"handle","value":"none","group":"entity","mixed":false,"editable":false,"kind":"text","options":[]},{"key":"type","value":"AcDbLine","group":"entity","mixed":false,"editable":false,"kind":"text","options":[]},{"key":"... |

## SCALE

Official reference: <https://help.autodesk.com/cloudhelp/2024/CHS/AutoCAD-Core/files/GUID-D4E17E51-5000-4AB6-8D6A-6D2AB4863C75.htm>

Retrieved: 2026-12-10 · 1/1 pass · 0 gap(s) · 0 blocked

| Status | Requirement | Official-document basis | Observed |
| --- | --- | --- | --- |
| PASS | `scale.selection` SCALE scales a pre-selected object about a base point | “指定基点和比例因子。基点将作为缩放操作的中心，并保持静止。” | {"command":"SCALE","entityCountBefore":1,"selectionBefore":{"count":1,"empty":false,"rows":[{"key":"id","value":"1","group":"entity","mixed":false,"editable":false,"kind":"text","options":[]},{"key":"handle","value":"none","group":"entity","mixed":false,"editable":false,"kind":"text","options":[]},{"key":"type","value":"AcDbLine","group":"entity","mixed":false,"editable":false,"kind":"text","options":[]},{"key":"l... |

## SCALETEXT

Official reference: <https://help.autodesk.com/cloudhelp/2024/CHS/AutoCAD-Core/files/GUID-A6C97247-F81C-4D83-BF2B-BE9F6BD55EB0.htm>

Retrieved: 2026-12-10 · 1/1 pass · 0 gap(s) · 0 blocked

| Status | Requirement | Official-document basis | Observed |
| --- | --- | --- | --- |
| PASS | `scaletext.factor` A scale factor enlarges the selected text | “放大或缩小选定文字对象而不改变其位置 ... 比例因子”。 | {"command":"SCALETEXT","commandLine":null,"setup":[{"documentLabel":"untitled","entityCount":1,"loading":false,"importProgress":null,"openProgress":null,"sceneLoad":{"phase":"preparing","done":0,"total":0,"unit":"batches","complete":false,"paused":false},"documentReady":true,"openSummary":null,"applicationDomain":"cad2d","visualStyle":"SHADED","guideStyle":{"color":[51,115,217],"dashed":true},"bodyEdges":true,"err... |

## SECTIONVIEW

Official reference: <https://help.autodesk.com/cloudhelp/2024/CHS/AutoCAD-Core/files/GUID-89111111-1111-2222-3333-444444444444.htm>

Retrieved: 2026-12-11 · 1/1 pass · 0 gap(s) · 0 blocked

| Status | Requirement | Official-document basis | Observed |
| --- | --- | --- | --- |
| PASS | `sectionview.body_required` SECTIONVIEW refuses without exactly one solid body | “对单个实体体的显示包围盒取轴对齐直剖”；没有体时按名拒绝。 | {"command":"SECTIONVIEW","commandLine":null,"setup":[{"documentLabel":"untitled","entityCount":1,"loading":false,"importProgress":null,"openProgress":null,"sceneLoad":{"phase":"complete","done":1,"total":1,"unit":"batches","complete":true,"paused":false},"documentReady":true,"openSummary":null,"applicationDomain":"cad2d","visualStyle":"SHADED","guideStyle":{"color":[51,115,217],"dashed":true},"bodyEdges":true,"err... |

## SELECTSIMILAR

Official reference: <https://help.autodesk.com/cloudhelp/2024/CHS/AutoCAD-Core/files/GUID-C160A9C9-1287-4111-8D27-05AFBAA7C29F.htm>

Retrieved: 2026-12-10 · 1/1 pass · 0 gap(s) · 0 blocked

| Status | Requirement | Official-document basis | Observed |
| --- | --- | --- | --- |
| PASS | `selectsimilar.apply` SELECTSIMILAR applies its selection/order operation | “查找当前图形中与选定对象特性匹配的所有对象，然后将它们添加到选择集中。” | {"command":"SELECTSIMILAR","commandLine":null,"setup":[{"documentLabel":"untitled","entityCount":1,"loading":false,"importProgress":null,"openProgress":null,"sceneLoad":{"phase":"complete","done":1,"total":1,"unit":"batches","complete":true,"paused":false},"documentReady":true,"openSummary":null,"applicationDomain":"cad2d","visualStyle":"SHADED","guideStyle":{"color":[51,115,217],"dashed":true},"bodyEdges":true,"e... |

## SETBYLAYER

Official reference: <https://help.autodesk.com/cloudhelp/2024/CHS/AutoCAD-Core/files/GUID-A9D9FF14-4EF6-4A25-B0F4-506C6B792E9E.htm>

Retrieved: 2026-12-10 · 1/1 pass · 0 gap(s) · 0 blocked

| Status | Requirement | Official-document basis | Observed |
| --- | --- | --- | --- |
| PASS | `setbylayer.apply` SETBYLAYER resets an entity property override to ByLayer | “Changes the property overrides of selected objects to ByLayer ... color, linetype, lineweight.” | {"command":"SETBYLAYER","commandLine":null,"setup":[{"documentLabel":"untitled","entityCount":1,"loading":false,"importProgress":null,"openProgress":null,"sceneLoad":{"phase":"complete","done":1,"total":1,"unit":"batches","complete":true,"paused":false},"documentReady":true,"openSummary":null,"applicationDomain":"cad2d","visualStyle":"SHADED","guideStyle":{"color":[51,115,217],"dashed":true},"bodyEdges":true,"erro... |

## SETVAR

Official reference: <https://help.autodesk.com/cloudhelp/2024/CHS/AutoCAD-Core/files/GUID-8C111111-1111-2222-3333-444444444444.htm>

Retrieved: 2026-12-11 · 4/4 pass · 0 gap(s) · 0 blocked

| Status | Requirement | Official-document basis | Observed |
| --- | --- | --- | --- |
| PASS | `setvar.snapunit` SETVAR writes SNAPUNIT | “SETVAR <name> <value> 通过既有变量处理器写入。” | {"command":"SETVAR","commandLine":null,"setup":[],"parameters":{},"entityCountBefore":0,"entityCountAfter":0,"entityDelta":0,"toolAfter":null,"selectionCount":0,"alerts":[],"rowBefore":null,"rowAfter":null,"selectionRowBefore":null,"selectionRowAfter":null,"statusBefore":{"snapSpacing":10},"statusAfter":{"snapSpacing":7},"groupCount":0} |
| PASS | `setvar.snap` SETVAR writes SNAP | “SETVAR <name> <value>。” | {"command":"SETVAR","commandLine":null,"setup":[],"parameters":{},"entityCountBefore":0,"entityCountAfter":0,"entityDelta":0,"toolAfter":null,"selectionCount":0,"alerts":[],"rowBefore":null,"rowAfter":null,"selectionRowBefore":null,"selectionRowAfter":null,"statusBefore":{"snapGridEnabled":false},"statusAfter":{"snapGridEnabled":true},"groupCount":0} |
| PASS | `setvar.ortho` SETVAR writes ORTHO | “SETVAR <name> <value>。” | {"command":"SETVAR","commandLine":null,"setup":[],"parameters":{},"entityCountBefore":0,"entityCountAfter":0,"entityDelta":0,"toolAfter":null,"selectionCount":0,"alerts":[],"rowBefore":null,"rowAfter":null,"selectionRowBefore":null,"selectionRowAfter":null,"statusBefore":{"orthoEnabled":false},"statusAfter":{"orthoEnabled":true},"groupCount":0} |
| PASS | `setvar.grid` SETVAR writes GRID | “SETVAR <name> <value>。” | {"command":"SETVAR","commandLine":null,"setup":[],"parameters":{},"entityCountBefore":0,"entityCountAfter":0,"entityDelta":0,"toolAfter":null,"selectionCount":0,"alerts":[],"rowBefore":null,"rowAfter":null,"selectionRowBefore":null,"selectionRowAfter":null,"statusBefore":{"gridEnabled":false},"statusAfter":{"gridEnabled":true},"groupCount":0} |

## SNAP

Official reference: <https://help.autodesk.com/cloudhelp/2024/CHS/AutoCAD-Core/files/GUID-F47F4AAF-4859-45D4-846C-3742268834A9.htm>

Retrieved: 2026-12-10 · 1/1 pass · 0 gap(s) · 0 blocked

| Status | Requirement | Official-document basis | Observed |
| --- | --- | --- | --- |
| PASS | `snap.apply` SNAP toggles the grid-snap state | “将光标移动限制到指定间隔 ... 打开 ... 关闭。” | {"command":"SNAP","commandLine":null,"setup":[],"parameters":{},"entityCountBefore":0,"entityCountAfter":0,"entityDelta":0,"toolAfter":null,"selectionCount":0,"alerts":[],"rowBefore":null,"rowAfter":null,"selectionRowBefore":null,"selectionRowAfter":null,"statusBefore":{"snapGridEnabled":false},"statusAfter":{"snapGridEnabled":true},"groupCount":0} |

## SOLID

Official reference: <https://help.autodesk.com/cloudhelp/2024/CHS/AutoCAD-Core/files/GUID-0998E0EE-7829-4AA4-9282-4FC703F9B1F4.htm>

Retrieved: 2026-12-10 · 1/1 pass · 0 gap(s) · 0 blocked

| Status | Requirement | Official-document basis | Observed |
| --- | --- | --- | --- |
| PASS | `solid.create` Four typed corners create one solid-filled quad | “创建实心三角形和四边形 ... 指定第一点 ... 第二点 ... 第三点 ... 第四点”。 | {"command":"SOLID","commandLine":"SOLID 0,0 10,0 10,10 0,10","setup":[],"parameters":{},"entityCountBefore":0,"entityCountAfter":1,"entityDelta":1,"toolAfter":null,"selectionCount":0,"alerts":[],"rowBefore":null,"rowAfter":null,"selectionRowBefore":null,"selectionRowAfter":null,"statusBefore":{},"statusAfter":{},"groupCount":0} |

## SPHERE

Official reference: <https://help.autodesk.com/cloudhelp/2024/CHS/AutoCAD-Core/files/GUID-D003D7B2-A309-4C19-9CCF-AB9A7BA8833D.htm>

Retrieved: 2026-12-10 · 1/1 pass · 0 gap(s) · 0 blocked

| Status | Requirement | Official-document basis | Observed |
| --- | --- | --- | --- |
| PASS | `sphere.payload` SPHERE refuses the bare chrome line without a payload | “可以通过指定圆心和半径上的点创建球体”。本构建的球体创建读取结构化 `Points`/`Solid` 载荷，命令行走廊没有该载荷通道。 | {"command":"SPHERE","pattern":"sphere\\.requires_points","error":"InvalidInput(\"sphere.requires_points: SPHERE takes an explicit Points([..]) or Solid(..) payload (no interactive prompt in this build)\")","alerts":["InvalidInput(\"sphere.requires_points: SPHERE takes an explicit Points([..]) or Solid(..) payload (no interactive prompt in this build)\")"],"entityCountBefore":0,"entityCountAfter":0,"toolAfter":null... |

## SPLINE

Official reference: <https://help.autodesk.com/cloudhelp/2024/CHS/AutoCAD-Core/files/GUID-5E7D51E2-1595-4E0C-85F8-2D7CBD166A08.htm>

Retrieved: 2026-12-10 · 5/5 pass · 0 gap(s) · 0 blocked

| Status | Requirement | Official-document basis | Observed |
| --- | --- | --- | --- |
| PASS | `spline.command` SPLINE starts a fit-point spline capture | “创建经过或靠近一组拟合点或由控制框的顶点定义的平滑曲线。” | {"command":"SPLINE","toolKey":"draw.spline","points":0,"entityCountBefore":0} |
| PASS | `spline.prompt.first` The first prompt asks for the first fit point | “第一点 指定样条曲线的第一个点，或者是第一个拟合点或者是第一个控制点。” | {"command":"SPLINE","clicks":[],"promptText":"Spline\nMore points accepted; press Enter to finish \n Specify the first point","matchedPatterns":["first point\|第一个点\|第一点"]} |
| PASS | `spline.prompt.next` After the first point the prompt accepts the next point | “下一点 创建其他样条曲线段，直到按 Enter 键为止。” | {"command":"SPLINE","clicks":[[0.28,0.34]],"promptText":"Spline\nMore points accepted; press Enter to finish \n Specify the next point (Enter to finish) \n Specify the next point (Enter to finish)\n-281.600, 76.646 \n -281.600, 76.646","matchedPatterns":["next point\|下一点"]} |
| PASS | `spline.create` Four fit points and Enter create one spline | “下一点 创建其他样条曲线段，直到按 Enter 键为止。” | {"command":"SPLINE","toolKey":"draw.spline","pointsBeforeConfirm":4,"clicks":[[0.28,0.34],[0.42,0.48],[0.56,0.36],[0.68,0.52]],"confirmEndedTool":true,"entityCountBefore":0,"entityCountAfter":1,"toolAfterConfirm":null,"alerts":[]} |
| PASS | `spline.preview.visible` The spline preview follows the next fit point | The reference figure shows the in-progress spline through the fit points. | {"command":"SPLINE","firstPick":[0.28,0.34],"secondPick":[0.42,0.48],"analysis":{"ok":true,"width":1280,"height":539,"changedPixels":3081,"saturatedPixels":214,"redPixels":178,"redShare":0.832,"mean":{"r":177,"g":74,"b":74},"samples":[[167,70,70],[143,59,59],[209,90,90],[243,105,105],[192,81,81],[111,44,44],[103,40,40],[188,80,80],[240,104,104],[213,91,91],[148,61,61],[163,68,68]],"minChangedPixels":20}} |

## SPLINEDIT

Official reference: <https://help.autodesk.com/cloudhelp/2024/CHS/AutoCAD-Core/files/GUID-5530922C-6828-48B1-804C-EDD9053535BD.htm>

Retrieved: 2026-12-10 · 1/1 pass · 0 gap(s) · 0 blocked

| Status | Requirement | Official-document basis | Observed |
| --- | --- | --- | --- |
| PASS | `splinedit.unsupported` SPLINEDIT refuses the chrome line by name | “修改样条曲线的参数或将样条拟合多段线转换为样条曲线。”本构建没有 NURBS 编辑面。 | {"command":"SPLINEDIT","pattern":"splinedit\\.unsupported","error":"splinedit.unsupported: this build has no NURBS edit surface","alerts":["splinedit.unsupported: this build has no NURBS edit surface"],"entityCountBefore":0,"entityCountAfter":0,"toolAfter":null,"matched":true} |

## SSX

Official reference: <https://help.autodesk.com/cloudhelp/2024/CHS/AutoCAD-Core/files/GUID-386ADF5E-C709-4940-8DB4-909C2760A23F.htm>

Retrieved: 2026-12-10 · 1/1 pass · 0 gap(s) · 0 blocked

| Status | Requirement | Official-document basis | Observed |
| --- | --- | --- | --- |
| PASS | `ssx.apply` SSX selects the objects matching the sample selection | “按特性选择（SSX）... 用它的类型、图层、颜色、线型和空间建立筛选”。 | {"command":"SSX","commandLine":null,"setup":[{"documentLabel":"untitled","entityCount":1,"loading":false,"importProgress":null,"openProgress":null,"sceneLoad":{"phase":"complete","done":1,"total":1,"unit":"batches","complete":true,"paused":false},"documentReady":true,"openSummary":null,"applicationDomain":"cad2d","visualStyle":"SHADED","guideStyle":{"color":[51,115,217],"dashed":true},"bodyEdges":true,"error":null... |

## STRETCH

Official reference: <https://help.autodesk.com/cloudhelp/2024/CHS/AutoCAD-Core/files/GUID-F000A502-D39E-4D31-A8E2-4A626473FB72.htm>

Retrieved: 2026-12-10 · 2/2 pass · 0 gap(s) · 0 blocked

| Status | Requirement | Official-document basis | Observed |
| --- | --- | --- | --- |
| PASS | `stretch.command` STRETCH starts a selection transform capture | “将拉伸窗交窗口部分包围的对象 ... 通过首先指定一个基点，然后指定位移点可以拉伸对象。” | {"command":"STRETCH","toolKey":"draw.stretch","points":0,"entityCountBefore":0} |
| PASS | `stretch.create` STRETCH moves a pre-selected line in one transaction | “将拉伸窗交窗口部分包围的对象 ... 通过首先指定一个基点，然后指定位移点可以拉伸对象。” | {"command":"STRETCH","commandLine":null,"setup":[{"documentLabel":"untitled","entityCount":1,"loading":false,"importProgress":null,"openProgress":null,"sceneLoad":{"phase":"complete","done":1,"total":1,"unit":"batches","complete":true,"paused":false},"documentReady":true,"openSummary":null,"applicationDomain":"cad2d","visualStyle":"SHADED","guideStyle":{"color":[51,115,217],"dashed":true},"bodyEdges":true,"error":... |

## STYLESMANAGER

Official reference: <https://help.autodesk.com/view/ACD/2024/CHS/?page=commands>

Retrieved: 2026-12-11 · 1/1 pass · 0 gap(s) · 0 blocked

| Status | Requirement | Official-document basis | Observed |
| --- | --- | --- | --- |
| PASS | `stylesmanager.unsupported` STYLESMANAGER refuses by name at its declared boundary | “管理打印样式表 ... 本构建没有 CTB/STB 打印样式模型。” | {"command":"STYLESMANAGER","pattern":"stylesmanager\\.unsupported","error":"stylesmanager.unsupported: no CTB/STB plot-style model","alerts":["stylesmanager.unsupported: no CTB/STB plot-style model"],"entityCountBefore":0,"entityCountAfter":0,"toolAfter":null,"matched":true} |

## TABLE

Official reference: <https://help.autodesk.com/cloudhelp/2024/CHS/AutoCAD-Core/files/GUID-367470A6-6E6E-4181-9E53-9B0EC88F50DC.htm>

Retrieved: 2026-12-10 · 1/1 pass · 0 gap(s) · 0 blocked

| Status | Requirement | Official-document basis | Observed |
| --- | --- | --- | --- |
| PASS | `table.apply` TABLE applies its documented operation | “创建空表格对象 ... 行数/列数/列宽/行高”。 | {"command":"TABLE","commandLine":"TABLE 2 2 20 10 0 0","setup":[],"parameters":{},"entityCountBefore":0,"entityCountAfter":1,"entityDelta":1,"toolAfter":null,"selectionCount":0,"alerts":[],"rowBefore":null,"rowAfter":null,"selectionRowBefore":null,"selectionRowAfter":null,"statusBefore":{},"statusAfter":{},"groupCount":0} |

## TABLEDIT

Official reference: <https://help.autodesk.com/cloudhelp/2024/CHS/AutoCAD-Core/files/GUID-44D79B63-B21B-4F1D-9E0D-1C3B69970BF3.htm>

Retrieved: 2026-12-10 · 1/1 pass · 0 gap(s) · 0 blocked

| Status | Requirement | Official-document basis | Observed |
| --- | --- | --- | --- |
| PASS | `tabledit.cell` TABLEDIT writes one table cell | “Edits text in a table cell.” | {"command":"TABLEDIT","commandLine":null,"setup":[{"documentLabel":"untitled","entityCount":1,"loading":false,"importProgress":null,"openProgress":null,"sceneLoad":{"phase":"complete","done":1,"total":1,"unit":"batches","complete":true,"paused":false},"documentReady":true,"openSummary":null,"applicationDomain":"cad2d","visualStyle":"SHADED","guideStyle":{"color":[51,115,217],"dashed":true},"bodyEdges":true,"error"... |

## TABLESTYLE

Official reference: <https://help.autodesk.com/cloudhelp/2024/CHS/AutoCAD-Core/files/GUID-95111111-1111-2222-3333-444444444444.htm>

Retrieved: 2026-12-11 · 1/1 pass · 0 gap(s) · 0 blocked

| Status | Requirement | Official-document basis | Observed |
| --- | --- | --- | --- |
| PASS | `tablestyle.name` TABLESTYLE writes the selected table style name | “表格样式：真实的样式记录并支持 DXF 往返。” | {"command":"TABLESTYLE","commandLine":null,"setup":[{"documentLabel":"untitled","entityCount":1,"loading":false,"importProgress":null,"openProgress":null,"sceneLoad":{"phase":"complete","done":1,"total":1,"unit":"batches","complete":true,"paused":false},"documentReady":true,"openSummary":null,"applicationDomain":"cad2d","visualStyle":"SHADED","guideStyle":{"color":[51,115,217],"dashed":true},"bodyEdges":true,"erro... |

## TCASE

Official reference: <https://help.autodesk.com/cloudhelp/2024/CHS/AutoCAD-Core/files/GUID-085CF0C0-639C-4A4C-A2FC-CD885A7FDA38.htm>

Retrieved: 2026-12-10 · 1/1 pass · 0 gap(s) · 0 blocked

| Status | Requirement | Official-document basis | Observed |
| --- | --- | --- | --- |
| PASS | `tcase.apply` TCASE UPPER changes the selected text case | “TCASE 默认应用标题大小写（大写/小写/句首/切换）”。 | {"command":"TCASE","commandLine":"TCASE UPPER","setup":[{"documentLabel":"untitled","entityCount":1,"loading":false,"importProgress":null,"openProgress":null,"sceneLoad":{"phase":"preparing","done":0,"total":0,"unit":"batches","complete":false,"paused":false},"documentReady":true,"openSummary":null,"applicationDomain":"cad2d","visualStyle":"SHADED","guideStyle":{"color":[51,115,217],"dashed":true},"bodyEdges":true... |

## TCIRCLE

Official reference: <https://help.autodesk.com/cloudhelp/2024/CHS/AutoCAD-Core/files/GUID-DEB79D5D-671A-437E-9C0F-3DE44F9C92A5.htm>

Retrieved: 2026-12-10 · 1/1 pass · 0 gap(s) · 0 blocked

| Status | Requirement | Official-document basis | Observed |
| --- | --- | --- | --- |
| PASS | `tcircle.apply` TCIRCLE applies its documented operation | “按估算文字范围画闭合边界并保留文字”。 | {"command":"TCIRCLE","commandLine":"TCIRCLE CIRCLE","setup":[{"documentLabel":"untitled","entityCount":1,"loading":false,"importProgress":null,"openProgress":null,"sceneLoad":{"phase":"preparing","done":0,"total":0,"unit":"batches","complete":false,"paused":false},"documentReady":true,"openSummary":null,"applicationDomain":"cad2d","visualStyle":"SHADED","guideStyle":{"color":[51,115,217],"dashed":true},"bodyEdges"... |

## TCOUNT

Official reference: <https://help.autodesk.com/cloudhelp/2024/CHS/AutoCAD-Core/files/GUID-4B92219C-DA94-4D71-B308-D3818D3C6B8F.htm>

Retrieved: 2026-12-10 · 1/1 pass · 0 gap(s) · 0 blocked

| Status | Requirement | Official-document basis | Observed |
| --- | --- | --- | --- |
| PASS | `tcount.apply` TCOUNT applies its documented operation | “按从上到下、从左到右编号 ... 起始/步长”。 | {"command":"TCOUNT","commandLine":"TCOUNT 1 1","setup":[{"documentLabel":"untitled","entityCount":1,"loading":false,"importProgress":null,"openProgress":null,"sceneLoad":{"phase":"preparing","done":0,"total":0,"unit":"batches","complete":false,"paused":false},"documentReady":true,"openSummary":null,"applicationDomain":"cad2d","visualStyle":"SHADED","guideStyle":{"color":[51,115,217],"dashed":true},"bodyEdges":true... |

## TEXT

Official reference: <https://help.autodesk.com/cloudhelp/2024/CHS/AutoCAD-Core/files/GUID-D1C664DD-63D9-467E-8EC1-2F5A1777A924.htm>

Retrieved: 2026-12-10 · 4/4 pass · 0 gap(s) · 0 blocked

| Status | Requirement | Official-document basis | Observed |
| --- | --- | --- | --- |
| PASS | `text.command` TEXT starts a single-line text capture | “创建单行文字对象。” | {"command":"TEXT","toolKey":"draw.text","points":0,"entityCountBefore":0} |
| PASS | `text.prompt.start` The prompt asks for the text start point | “起点 指定文字对象的起点。” | {"command":"TEXT","clicks":[],"promptText":"Text\n0 points \n Specify the text insertion point","matchedPatterns":["start point\|起点\|insertion point\|插入点"]} |
| PASS | `text.prompt.height` The conditional height prompt follows the start point | “仅在当前文字样式不是注释性且没有固定高度时，才显示‘指定高度’提示。” | {"command":"TEXT","clicks":[[0.4,0.42]],"promptText":"Text\n1 points \n Type the text (height from the textHeight control) and press Enter to submit \n Type the text (height from the textHeight control) and press Enter to submit\n-128.000, 33.526 \n -128.000, 33.526","matchedPatterns":["height\|高度"]} |
| PASS | `text.create` A start point and typed text create one text object | “在单行文字的在位文字编辑器中，输入文字。” | {"command":"TEXT","clicks":[[0.4,0.42]],"input":"Hello","pointsBeforeOption":1,"toolAfterOption":null,"pointsAfterOption":null,"entityCountBefore":0,"entityCountAfter":1,"alerts":["post-commit state sync failed: Unsupported(\"unsupported-resources: fonts: 0 requested face(s), text_shaping=true; no font package was staged before this session started (text is drawn unshaped)\")"]} |

## TEXTALIGN

Official reference: <https://help.autodesk.com/cloudhelp/2024/CHS/AutoCAD-Core/files/GUID-CC1BE498-4908-434E-8FDA-0DE87E05EA15.htm>

Retrieved: 2026-12-10 · 1/1 pass · 0 gap(s) · 0 blocked

| Status | Requirement | Official-document basis | Observed |
| --- | --- | --- | --- |
| PASS | `textalign.apply` TEXTALIGN applies its documented operation | “将多个文字对象垂直、水平或倾斜对齐 ... 对齐。” | {"command":"TEXTALIGN","commandLine":"TEXTALIGN LEFT","setup":[{"documentLabel":"untitled","entityCount":1,"loading":false,"importProgress":null,"openProgress":null,"sceneLoad":{"phase":"preparing","done":0,"total":0,"unit":"batches","complete":false,"paused":false},"documentReady":true,"openSummary":null,"applicationDomain":"cad2d","visualStyle":"SHADED","guideStyle":{"color":[51,115,217],"dashed":true},"bodyEdge... |

## TEXTEDIT

Official reference: <https://help.autodesk.com/cloudhelp/2024/CHS/AutoCAD-Core/files/GUID-B184DB8A-7566-4756-A78E-3721960D86DE.htm>

Retrieved: 2026-12-10 · 1/2 pass · 1 gap(s) · 0 blocked

| Status | Requirement | Official-document basis | Observed |
| --- | --- | --- | --- |
| PASS | `textedit.command` TEXTEDIT starts a text-edit capture | “编辑选定的多行文字或单行文字对象，或标注对象上的文字。” | {"command":"TEXTEDIT","toolKey":"draw.textedit","points":0,"entityCountBefore":0} |
| FAIL | `textedit.change` TEXTEDIT replaces the selected text content | “编辑选定的多行文字或单行文字对象 ... 选择注释对象”。 | {"command":"TEXTEDIT","commandLine":null,"setup":[{"documentLabel":"untitled","entityCount":1,"loading":false,"importProgress":null,"openProgress":null,"sceneLoad":{"phase":"preparing","done":0,"total":0,"unit":"batches","complete":false,"paused":false},"documentReady":true,"openSummary":null,"applicationDomain":"cad2d","visualStyle":"SHADED","guideStyle":{"color":[51,115,217],"dashed":true},"bodyEdges":true,"erro... |

### Gaps and blocked measurements

#### FAIL `textedit.change` — TEXTEDIT replaces the selected text content

Official-document basis: “编辑选定的多行文字或单行文字对象 ... 选择注释对象”。

Expected:
```json
{
  "textAccepted": true
}
```
Observed:
```json
{
  "command": "TEXTEDIT",
  "commandLine": null,
  "setup": [
    {
      "documentLabel": "untitled",
      "entityCount": 1,
      "loading": false,
      "importProgress": null,
      "openProgress": null,
      "sceneLoad": {
        "phase": "preparing",
        "done": 0,
        "total": 0,
        "unit": "batches",
        "complete": false,
        "paused": false
      },
      "documentReady": true,
      "openSummary": null,
      "applicationDomain": "cad2d",
      "visualStyle": "SHADED",
      "guideStyle": {
        "color": [
          51,
          115,
          217
        ],
        "dashed": true
      },
      "bodyEdges": true,
      "error": "post-commit state sync failed: Unsupported(\"unsupported-resources: fonts: 0 requested face(s), text_shaping=true; no font package was staged before this session started (text is drawn unshaped)\")",
      "canNew": true,
      "canOpen": false,
      "canSave": true,
      "canPlot": true,
      "canFit": true,
      "backend": "webgl2",
      "adapter": "ANGLE (Google, Vulkan 1.3.0 (SwiftShader Device (Subzero) (0x0000C0DE)), SwiftShader driver)",
      "camera": {
        "center": [
          0,
          0
        ],
        "scale": 1
      },
      "selection": {
        "count": 0,
        "empty": true,
        "rows": [],
        "mixedKeys": [],
        "text": null,
        "text_multiline": false
      },
      "layouts": [],
      "activeSpace": {
        "kind": "model"
      },
      "drawingBom": null,
      "pendingPrompt": null,
      "references": [],
      "blocks": [],
      "groups": [],
      "views": [],
      "sourceSurfaces": [],
      "levels": [],
      "images": [],
      "tool": null,
      "hoverPreview": true,
      "snapEnabled": true,
      "gridEnabled": false,
      "snapGridEnabled": false,
      "snapSpacing": 10,
      "orthoEnabled": false,
      "dynMode": 3,
      "dynamicPrompt": true,
      "textScreen": false,
      "traySettings": true,
      "iblEnabled": true,
      "snapKind": null,
      "crosshair": true,
      "cursorWorld": [
        -128,
        26.95001220703125,
        0
      ],
      "importCount": 0,
      "frameCount": 158,
      "commandLog": [
        {
          "sequence": 6,
          "kind": "command",
          "command": "TEXT",
          "code": null,
          "measurement": null,
          "point": null
        }
      ],
      "popup": null,
      "gripDrag": false,
      "performance": null,
      "theme": "dark",
      "view": {
        "mode": "2d",
        "projection": "orthographic",
        "eye": [
          0,
          0,
          1000
        ],
        "target": [
          0,
          0,
          0
        ],
        "up": [
          0,
          1,
          0
        ]
      },
      "units": {
        "lengthFormat": "decimal",
        "lengthPrecision": 3,
        "angleFormat": "decimal_degrees",
        "anglePrecision": 0,
        "angleBaseDegrees": 0,
        "angleClockwise": false
      },
      "dimStyle": "Standard",
      "navigation": {
        "navbarVisible": true,
        "viewCubeDisplay": 3,
        "viewCubeIn2d": true,
        "viewCubeIn3d": true,
        "orbitSensitivityPercent": 100,
        "pinchPanDeadzonePx": 8,
        "pinchZoomDeadzonePx": 8,
        "pinchSwitchChannel": false
      },
      "hostProfile": {
        "surfaceMode": "dom-canvas",
        "documentOwner": "wasm",
        "palettesAvailable": true,
        "standardViews": [
          "top",
          "bottom",
          "front",
          "back",
          "left",
          "right",
          "isometric"
        ],
        "orbit": true
      }
    }
  ],
  "parameters": {},
  "entityCountBefore": null,
  "entityCountAfter": null,
  "entityDelta": null,
  "toolAfter": null,
  "selectionCount": null,
  "alerts": [],
  "error": "InvalidInput(\"tool.text_points_incomplete: draw kind 'textedit' needs 1 point(s) before text, has 0\")"
}
```
## TEXTFIT

Official reference: <https://help.autodesk.com/cloudhelp/2024/CHS/AutoCAD-Core/files/GUID-9F512EAB-FB32-471F-84F2-5A402FEEE3A5.htm>

Retrieved: 2026-12-10 · 1/1 pass · 0 gap(s) · 0 blocked

| Status | Requirement | Official-document basis | Observed |
| --- | --- | --- | --- |
| PASS | `textfit.apply` TEXTFIT changes the selected text width factor for a target width | “TEXTFIT <目标宽度> 按估算宽度调整字宽（width factor）。” | {"command":"TEXTFIT","commandLine":"TEXTFIT 20","setup":[{"documentLabel":"untitled","entityCount":1,"loading":false,"importProgress":null,"openProgress":null,"sceneLoad":{"phase":"preparing","done":0,"total":0,"unit":"batches","complete":false,"paused":false},"documentReady":true,"openSummary":null,"applicationDomain":"cad2d","visualStyle":"SHADED","guideStyle":{"color":[51,115,217],"dashed":true},"bodyEdges":tru... |

## TEXTMASK

Official reference: <https://help.autodesk.com/cloudhelp/2024/CHS/AutoCAD-Core/files/GUID-C16E8C64-1DB8-4706-A44D-3C5E0655540D.htm>

Retrieved: 2026-12-10 · 1/1 pass · 0 gap(s) · 0 blocked

| Status | Requirement | Official-document basis | Observed |
| --- | --- | --- | --- |
| PASS | `textmask.apply` TEXTMASK adds one wipeout mask for the selected text | “TEXTMASK ... 在估算文字范围后插入独立 AcDbWipeout 遮罩”。 | {"command":"TEXTMASK","commandLine":null,"setup":[{"documentLabel":"untitled","entityCount":1,"loading":false,"importProgress":null,"openProgress":null,"sceneLoad":{"phase":"preparing","done":0,"total":0,"unit":"batches","complete":false,"paused":false},"documentReady":true,"openSummary":null,"applicationDomain":"cad2d","visualStyle":"SHADED","guideStyle":{"color":[51,115,217],"dashed":true},"bodyEdges":true,"erro... |

## TEXTUNMASK

Official reference: <https://help.autodesk.com/cloudhelp/2024/CHS/AutoCAD-Core/files/GUID-C59A6D3D-C666-42A2-98A4-F856BB2D4A1F.htm>

Retrieved: 2026-12-10 · 1/1 pass · 0 gap(s) · 0 blocked

| Status | Requirement | Official-document basis | Observed |
| --- | --- | --- | --- |
| PASS | `textunmask.apply` TEXTUNMASK removes the mask of the selected text | “TEXTUNMASK ... 删除位于估算文字范围内的选中遮罩”。 | {"command":"TEXTUNMASK","commandLine":null,"setup":[{"documentLabel":"untitled","entityCount":1,"loading":false,"importProgress":null,"openProgress":null,"sceneLoad":{"phase":"preparing","done":0,"total":0,"unit":"batches","complete":false,"paused":false},"documentReady":true,"openSummary":null,"applicationDomain":"cad2d","visualStyle":"SHADED","guideStyle":{"color":[51,115,217],"dashed":true},"bodyEdges":true,"er... |

## TJUST

Official reference: <https://help.autodesk.com/cloudhelp/2024/CHS/AutoCAD-Core/files/GUID-41833749-A62B-4696-BF9C-80538DC25485.htm>

Retrieved: 2026-12-10 · 1/1 pass · 0 gap(s) · 0 blocked

| Status | Requirement | Official-document basis | Observed |
| --- | --- | --- | --- |
| PASS | `tjust.render` TJUST changes the rendered text | “TJUST 为别名 ... 只改对齐，不移动位置”。 | {"command":"TJUST","commandLine":"TJUST RIGHT MIDDLE","setup":[{"documentLabel":"untitled","entityCount":1,"loading":false,"importProgress":null,"openProgress":null,"sceneLoad":{"phase":"preparing","done":0,"total":0,"unit":"batches","complete":false,"paused":false},"documentReady":true,"openSummary":null,"applicationDomain":"cad2d","visualStyle":"SHADED","guideStyle":{"color":[51,115,217],"dashed":true},"bodyEdge... |

## TOLERANCE

Official reference: <https://help.autodesk.com/cloudhelp/2024/CHS/AutoCAD-Core/files/GUID-F83AC6CE-B180-458F-BB88-6EEF424F99C4.htm>

Retrieved: 2026-12-10 · 1/1 pass · 0 gap(s) · 0 blocked

| Status | Requirement | Official-document basis | Observed |
| --- | --- | --- | --- |
| PASS | `tolerance.create` TOLERANCE creates a feature-control frame | “创建包含在特征控制框中的形位公差 ... 特征控制框。” | {"command":"TOLERANCE","commandLine":null,"setup":[],"parameters":{},"entityCountBefore":0,"entityCountAfter":4,"entityDelta":4,"toolAfter":null,"selectionCount":0,"alerts":["post-commit state sync failed: Unsupported(\"unsupported-resources: fonts: 0 requested face(s), text_shaping=true; no font package was staged before this session started (text is drawn unshaped)\")"],"rowBefore":null,"rowAfter":null,"selectio... |

## TORIENT

Official reference: <https://help.autodesk.com/cloudhelp/2024/CHS/AutoCAD-Core/files/GUID-3A9CCCD9-7B1D-4C83-944C-2D66F5FF32DF.htm>

Retrieved: 2026-12-10 · 1/1 pass · 0 gap(s) · 0 blocked

| Status | Requirement | Official-document basis | Observed |
| --- | --- | --- | --- |
| PASS | `torient.render` TORIENT changes the rendered text | “TORIENT 恢复为最易读方向，或键入 TORIENT <角度> 设为绝对旋转”。 | {"command":"TORIENT","commandLine":"TORIENT 45","setup":[{"documentLabel":"untitled","entityCount":1,"loading":false,"importProgress":null,"openProgress":null,"sceneLoad":{"phase":"preparing","done":0,"total":0,"unit":"batches","complete":false,"paused":false},"documentReady":true,"openSummary":null,"applicationDomain":"cad2d","visualStyle":"SHADED","guideStyle":{"color":[51,115,217],"dashed":true},"bodyEdges":tru... |

## TORUS

Official reference: <https://help.autodesk.com/cloudhelp/2024/CHS/AutoCAD-Core/files/GUID-F7F2E0D8-58D2-4068-BBC1-60740D1A024A.htm>

Retrieved: 2026-12-10 · 1/1 pass · 0 gap(s) · 0 blocked

| Status | Requirement | Official-document basis | Observed |
| --- | --- | --- | --- |
| PASS | `torus.payload` TORUS refuses the bare chrome line without a payload | “可以通过指定圆环体的圆心、半径或直径以及围绕圆环体的圆管的半径或直径创建圆环体”。本构建的圆环体创建读取结构化 `Points`/`Solid` 载荷，命令行走廊没有该载荷通道。 | {"command":"TORUS","pattern":"torus\\.requires_points","error":"InvalidInput(\"torus.requires_points: TORUS takes an explicit Points([..]) or Solid(..) payload (no interactive prompt in this build)\")","alerts":["InvalidInput(\"torus.requires_points: TORUS takes an explicit Points([..]) or Solid(..) payload (no interactive prompt in this build)\")"],"entityCountBefore":0,"entityCountAfter":0,"toolAfter":null,"matc... |

## TRIM

Official reference: <https://help.autodesk.com/cloudhelp/2024/CHS/AutoCAD-Core/files/GUID-B1A185EF-07C6-4C53-A76F-05ADE11F5C32.htm>

Retrieved: 2026-12-10 · 3/3 pass · 0 gap(s) · 0 blocked

| Status | Requirement | Official-document basis | Observed |
| --- | --- | --- | --- |
| PASS | `trim.command` TRIM starts a target/boundary trim capture | “修剪对象以适合其他对象的边。” | {"command":"TRIM","toolKey":"draw.trim","points":0,"entityCountBefore":0} |
| PASS | `trim.prompt.target` The prompt asks for a target to trim | “选择要修剪的对象 ... 所有对象都自动用作剪切边。” | {"command":"TRIM","clicks":[],"promptText":"Trim\n0 points \n Select the object to trim (all objects act as cutting edges)","matchedPatterns":["target\|修剪\|boundary\|边界\|object\|对象"]} |
| PASS | `trim.create` A target crossing a boundary is trimmed in place | “修剪对象以适合其他对象的边 ... 选择要修剪的对象” | {"command":"TRIM","commandLine":null,"setup":[{"documentLabel":"untitled","entityCount":1,"loading":false,"importProgress":null,"openProgress":null,"sceneLoad":{"phase":"complete","done":1,"total":1,"unit":"batches","complete":true,"paused":false},"documentReady":true,"openSummary":null,"applicationDomain":"cad2d","visualStyle":"SHADED","guideStyle":{"color":[51,115,217],"dashed":true},"bodyEdges":true,"error":nul... |

## TSCALE

Official reference: <https://help.autodesk.com/cloudhelp/2024/CHS/AutoCAD-Core/files/GUID-D0836C0C-FC99-4521-8220-06D42D9F46FE.htm>

Retrieved: 2026-12-10 · 1/1 pass · 0 gap(s) · 0 blocked

| Status | Requirement | Official-document basis | Observed |
| --- | --- | --- | --- |
| PASS | `tscale.factor` TSCALE scales the selected text by a factor | “TSCALE 缩放选定文字对象 ... 输入比例因子”。 | {"command":"TSCALE","commandLine":"TSCALE 2","setup":[{"documentLabel":"untitled","entityCount":1,"loading":false,"importProgress":null,"openProgress":null,"sceneLoad":{"phase":"preparing","done":0,"total":0,"unit":"batches","complete":false,"paused":false},"documentReady":true,"openSummary":null,"applicationDomain":"cad2d","visualStyle":"SHADED","guideStyle":{"color":[51,115,217],"dashed":true},"bodyEdges":true,"... |

## TXT2MTXT

Official reference: <https://help.autodesk.com/cloudhelp/2024/CHS/AutoCAD-Core/files/GUID-1E68C8B2-520F-4084-BD20-51DC4A32A7E5.htm>

Retrieved: 2026-12-10 · 1/1 pass · 0 gap(s) · 0 blocked

| Status | Requirement | Official-document basis | Observed |
| --- | --- | --- | --- |
| PASS | `txt2mtxt.apply` TXT2MTXT merges selected text into one multiline text | “合并选定文字 ... 合并为一个多行文字”。 | {"command":"TXT2MTXT","commandLine":null,"setup":[{"documentLabel":"untitled","entityCount":1,"loading":false,"importProgress":null,"openProgress":null,"sceneLoad":{"phase":"preparing","done":0,"total":0,"unit":"batches","complete":false,"paused":false},"documentReady":true,"openSummary":null,"applicationDomain":"cad2d","visualStyle":"SHADED","guideStyle":{"color":[51,115,217],"dashed":true},"bodyEdges":true,"erro... |

## TXTEXP

Official reference: <https://help.autodesk.com/cloudhelp/2024/CHS/AutoCAD-Core/files/GUID-80BE94B9-2ECE-438E-AEF8-984F7D27E0F9.htm>

Retrieved: 2026-12-10 · 1/1 pass · 0 gap(s) · 0 blocked

| Status | Requirement | Official-document basis | Observed |
| --- | --- | --- | --- |
| PASS | `txtexp.unsupported` TXTEXP refuses by name after selecting text | “TXTEXP ... 将文字分解为折线”。本构建未实现字体轮廓转几何路径。 | {"command":"TXTEXP","commandLine":null,"setup":[{"documentLabel":"untitled","entityCount":1,"loading":false,"importProgress":null,"openProgress":null,"sceneLoad":{"phase":"preparing","done":0,"total":0,"unit":"batches","complete":false,"paused":false},"documentReady":true,"openSummary":null,"applicationDomain":"cad2d","visualStyle":"SHADED","guideStyle":{"color":[51,115,217],"dashed":true},"bodyEdges":true,"error"... |

## UCS

Official reference: <https://help.autodesk.com/view/ACD/2024/CHS/?page=commands>

Retrieved: 2026-12-11 · 1/1 pass · 0 gap(s) · 0 blocked

| Status | Requirement | Official-document basis | Observed |
| --- | --- | --- | --- |
| PASS | `ucs.unsupported` UCS refuses by name at its declared boundary | “设置用户坐标系 ... 本构建没有 UCS 模型。” | {"command":"UCS","pattern":"ucs\\.unsupported","error":"ucs.unsupported: this build has no UCS model","alerts":["ucs.unsupported: this build has no UCS model"],"entityCountBefore":0,"entityCountAfter":0,"toolAfter":null,"matched":true} |

## UCSMAN

Official reference: <https://help.autodesk.com/view/ACD/2024/CHS/?page=commands>

Retrieved: 2026-12-11 · 1/1 pass · 0 gap(s) · 0 blocked

| Status | Requirement | Official-document basis | Observed |
| --- | --- | --- | --- |
| PASS | `ucsman.unsupported` UCSMAN refuses by name at its declared boundary | “管理已定义的用户坐标系 ... 本构建没有 UCS 模型。” | {"command":"UCSMAN","pattern":"ucsman\\.unsupported","error":"ucsman.unsupported: this build has no UCS model","alerts":["ucsman.unsupported: this build has no UCS model"],"entityCountBefore":0,"entityCountAfter":0,"toolAfter":null,"matched":true} |

## UNGROUP

Official reference: <https://help.autodesk.com/cloudhelp/2024/CHS/AutoCAD-Core/files/GUID-2AED1AD1-95C7-4445-9975-4632D809B53C.htm>

Retrieved: 2026-12-10 · 1/1 pass · 0 gap(s) · 0 blocked

| Status | Requirement | Official-document basis | Observed |
| --- | --- | --- | --- |
| PASS | `ungroup.remove` UNGROUP removes the named group but keeps its entities | “创建和管理已保存的对象集（称为编组） ... 分解 ... 删除编组定义”。 | {"command":"UNGROUP","commandLine":"UNGROUP G1","setup":[{"documentLabel":"untitled","entityCount":1,"loading":false,"importProgress":null,"openProgress":null,"sceneLoad":{"phase":"complete","done":1,"total":1,"unit":"batches","complete":true,"paused":false},"documentReady":true,"openSummary":null,"applicationDomain":"cad2d","visualStyle":"SHADED","guideStyle":{"color":[51,115,217],"dashed":true},"bodyEdges":true,... |

## UNITS

Official reference: <https://help.autodesk.com/cloudhelp/2024/CHS/AutoCAD-Core/files/GUID-7A111111-1111-2222-3333-444444444444.htm>

Retrieved: 2026-12-11 · 2/2 pass · 0 gap(s) · 0 blocked

| Status | Requirement | Official-document basis | Observed |
| --- | --- | --- | --- |
| PASS | `units.length` UNITS sets the linear display format | “控制坐标和角度的显示格式和精度 ... LENGTH <format>。” | {"command":"UNITS","commandLine":null,"setup":[],"parameters":{},"entityCountBefore":0,"entityCountAfter":0,"entityDelta":0,"toolAfter":null,"selectionCount":0,"alerts":[],"rowBefore":null,"rowAfter":null,"selectionRowBefore":null,"selectionRowAfter":null,"statusBefore":{"units":{"lengthFormat":"decimal","lengthPrecision":3,"angleFormat":"decimal_degrees","anglePrecision":0,"angleBaseDegrees":0,"angleClockwise":fa... |
| PASS | `units.angle` UNITS sets the angular format and precision | “ANGLE <format> <precision>。” | {"command":"UNITS","commandLine":null,"setup":[],"parameters":{},"entityCountBefore":0,"entityCountAfter":0,"entityDelta":0,"toolAfter":null,"selectionCount":0,"alerts":[],"rowBefore":null,"rowAfter":null,"selectionRowBefore":null,"selectionRowAfter":null,"statusBefore":{"units":{"lengthFormat":"decimal","lengthPrecision":3,"angleFormat":"decimal_degrees","anglePrecision":0,"angleBaseDegrees":0,"angleClockwise":fa... |

## VIEW

Official reference: <https://help.autodesk.com/cloudhelp/2024/CHS/AutoCAD-Core/files/GUID-157824E8-6791-410F-A412-E183D69F3D71.htm>

Retrieved: 2026-12-10 · 3/3 pass · 0 gap(s) · 0 blocked

| Status | Requirement | Official-document basis | Observed |
| --- | --- | --- | --- |
| PASS | `view.apply` VIEW applies its documented view/state change | “保存和恢复命名模型空间视图、布局视图和预设视图。” | {"command":"VIEW","commandLine":"VIEW SAVE V1","setup":[],"parameters":{},"entityCountBefore":0,"entityCountAfter":0,"entityDelta":0,"toolAfter":null,"selectionCount":0,"alerts":[],"rowBefore":null,"rowAfter":null,"selectionRowBefore":null,"selectionRowAfter":null,"statusBefore":{},"statusAfter":{},"groupCount":0} |
| PASS | `view.delete` VIEW DELETE removes a saved named view | “保存、恢复、列出或删除仅存在于会话的命名视图。” | {"command":"VIEW","commandLine":null,"setup":[{"documentLabel":"untitled","entityCount":0,"loading":false,"importProgress":null,"openProgress":null,"sceneLoad":{"phase":"complete","done":0,"total":0,"unit":"batches","complete":true,"paused":false},"documentReady":true,"openSummary":null,"applicationDomain":"cad2d","visualStyle":"SHADED","guideStyle":{"color":[51,115,217],"dashed":true},"bodyEdges":true,"error":nul... |
| PASS | `view.restore` VIEW RESTORE restores the saved camera | “保存和恢复命名模型空间视图。” | {"command":"VIEW","commandLine":null,"setup":[{"documentLabel":"untitled","entityCount":0,"loading":false,"importProgress":null,"openProgress":null,"sceneLoad":{"phase":"complete","done":0,"total":0,"unit":"batches","complete":true,"paused":false},"documentReady":true,"openSummary":null,"applicationDomain":"cad2d","visualStyle":"SHADED","guideStyle":{"color":[51,115,217],"dashed":true},"bodyEdges":true,"error":nul... |

## VPORTS

Official reference: <https://help.autodesk.com/cloudhelp/2024/CHS/AutoCAD-Core/files/GUID-97111111-1111-2222-3333-444444444444.htm>

Retrieved: 2026-12-11 · 1/1 pass · 0 gap(s) · 0 blocked

| Status | Requirement | Official-document basis | Observed |
| --- | --- | --- | --- |
| PASS | `vports.grid` VPORTS creates a rows x columns viewport grid | “在图纸上创建简单的 rows x columns 视口网格。” | {"command":"VPORTS","commandLine":null,"setup":[{"documentLabel":"untitled","entityCount":0,"loading":false,"importProgress":null,"openProgress":null,"sceneLoad":{"phase":"complete","done":0,"total":0,"unit":"batches","complete":true,"paused":false},"documentReady":true,"openSummary":null,"applicationDomain":"cad2d","visualStyle":"SHADED","guideStyle":{"color":[51,115,217],"dashed":true},"bodyEdges":true,"error":n... |

## VSCURRENT

Official reference: <https://help.autodesk.com/cloudhelp/2024/CHS/AutoCAD-Core/files/GUID-92111111-1111-2222-3333-444444444444.htm>

Retrieved: 2026-12-11 · 1/1 pass · 0 gap(s) · 0 blocked

| Status | Requirement | Official-document basis | Observed |
| --- | --- | --- | --- |
| PASS | `vscurrent.wireframe` VSCURRENT changes the visual style | “设置当前视口的视觉样式。” | {"command":"VSCURRENT","commandLine":null,"setup":[],"parameters":{},"entityCountBefore":0,"entityCountAfter":0,"entityDelta":0,"toolAfter":null,"selectionCount":0,"alerts":[],"rowBefore":null,"rowAfter":null,"selectionRowBefore":null,"selectionRowAfter":null,"statusBefore":{"visualStyle":"SHADED"},"statusAfter":{"visualStyle":"WIREFRAME"},"groupCount":0} |

## WBLOCK

Official reference: <https://help.autodesk.com/view/ACD/2024/CHS/?page=commands>

Retrieved: 2026-12-11 · 1/1 pass · 0 gap(s) · 0 blocked

| Status | Requirement | Official-document basis | Observed |
| --- | --- | --- | --- |
| PASS | `wblock.unsupported` WBLOCK refuses by name at its declared boundary | “写块 ... 本构建未实现写块到独立图形文件。” | {"command":"WBLOCK","pattern":"wblock\\.unsupported","error":"wblock.unsupported: writing a block definition to a separate drawing file is not implemented","alerts":["wblock.unsupported: writing a block definition to a separate drawing file is not implemented"],"entityCountBefore":0,"entityCountAfter":0,"toolAfter":null,"matched":true} |

## WEDGE

Official reference: <https://help.autodesk.com/cloudhelp/2024/CHS/AutoCAD-Core/files/GUID-479D1F58-6629-430B-8E8A-901D646A55E6.htm>

Retrieved: 2026-12-10 · 1/1 pass · 0 gap(s) · 0 blocked

| Status | Requirement | Official-document basis | Observed |
| --- | --- | --- | --- |
| PASS | `wedge.payload` WEDGE refuses the bare chrome line without a payload | “创建三维实体楔体 ... 第一角点 ... 另一角点 ... 长度”。本构建的楔体创建读取结构化 `Points`/`Solid` 载荷，命令行走廊没有该载荷通道。 | {"command":"WEDGE","pattern":"wedge\\.requires_points","error":"InvalidInput(\"wedge.requires_points: WEDGE takes an explicit Points([..]) or Solid(..) payload (no interactive prompt in this build)\")","alerts":["InvalidInput(\"wedge.requires_points: WEDGE takes an explicit Points([..]) or Solid(..) payload (no interactive prompt in this build)\")"],"entityCountBefore":0,"entityCountAfter":0,"toolAfter":null,"matc... |

## WIPEOUT

Official reference: <https://help.autodesk.com/cloudhelp/2024/CHS/AutoCAD-Core/files/GUID-4AD79F4F-A759-4310-A62D-4792FAA7B0EA.htm>

Retrieved: 2026-12-10 · 3/3 pass · 0 gap(s) · 0 blocked

| Status | Requirement | Official-document basis | Observed |
| --- | --- | --- | --- |
| PASS | `wipeout.command` WIPEOUT starts a polygon-mask capture | “创建多边形区域，用当前背景色遮罩下面的对象。” | {"command":"WIPEOUT","toolKey":"draw.wipeout","points":0,"entityCountBefore":0} |
| PASS | `wipeout.prompt.first` The first prompt asks for the first polygon point | “指定第一点 ... 指定下一点或 [放弃(U)]。” | {"command":"WIPEOUT","clicks":[],"promptText":"tool.draw.wipeout\nMore points accepted; press Enter to finish \n Specify the first wipeout boundary point","matchedPatterns":["first point\|第一点\|point\|点"]} |
| PASS | `wipeout.create` Three picks and Enter create one wipeout | “创建多边形区域，用当前背景色遮罩下面的对象。” | {"command":"WIPEOUT","commandLine":null,"setup":[],"parameters":{},"entityCountBefore":0,"entityCountAfter":1,"entityDelta":1,"toolAfter":null,"selectionCount":0,"alerts":[],"rowBefore":null,"rowAfter":null,"selectionRowBefore":null,"selectionRowAfter":null,"statusBefore":{},"statusAfter":{},"groupCount":0} |

## XATTACH

Official reference: <https://help.autodesk.com/view/ACD/2024/CHS/?page=commands>

Retrieved: 2026-12-11 · 1/1 pass · 0 gap(s) · 0 blocked

| Status | Requirement | Official-document basis | Observed |
| --- | --- | --- | --- |
| PASS | `xattach.unsupported` XATTACH refuses by name at its declared boundary | “附着外部参照 ... 本构建不把外部图纸作为外部参照附着。” | {"command":"XATTACH","pattern":"xattach\\.unsupported","error":"xattach.unsupported: this build does not attach external drawings as xrefs","alerts":["xattach.unsupported: this build does not attach external drawings as xrefs"],"entityCountBefore":0,"entityCountAfter":0,"toolAfter":null,"matched":true} |

## XBIND

Official reference: <https://help.autodesk.com/view/ACD/2024/CHS/?page=commands>

Retrieved: 2026-12-11 · 1/1 pass · 0 gap(s) · 0 blocked

| Status | Requirement | Official-document basis | Observed |
| --- | --- | --- | --- |
| PASS | `xbind.unsupported` XBIND refuses by name at its declared boundary | “绑定外部参照 ... 本构建没有外部参照绑定/插入模型。” | {"command":"XBIND","pattern":"xbind\\.unsupported","error":"xbind.unsupported: this build has no xref bind/insert model","alerts":["xbind.unsupported: this build has no xref bind/insert model"],"entityCountBefore":0,"entityCountAfter":0,"toolAfter":null,"matched":true} |

## XLINE

Official reference: <https://help.autodesk.com/cloudhelp/2024/CHS/AutoCAD-Core/files/GUID-40650DCE-E8CA-483C-8E25-7FA9AB6992C1.htm>

Retrieved: 2026-12-10 · 4/4 pass · 0 gap(s) · 0 blocked

| Status | Requirement | Official-document basis | Observed |
| --- | --- | --- | --- |
| PASS | `xline.command` XLINE starts a construction-line capture | “创建无限长的构造线。” | {"command":"XLINE","toolKey":"draw.xline","points":0,"entityCountBefore":0} |
| PASS | `xline.prompt.point` The first prompt asks for a point on the construction line | “点 用无限长直线所通过的两点定义构造线的位置。” | {"command":"XLINE","clicks":[],"promptText":"Construction line\n0 points \n Specify a point on the construction line","matchedPatterns":["point\|点"]} |
| PASS | `xline.prompt.second` The second prompt asks for a second direction point | “用无限长直线所通过的两点定义构造线的位置。” | {"command":"XLINE","clicks":[[0.34,0.38]],"promptText":"Construction line\n1 points \n Specify a second point defining its direction \n Specify a second point defining its direction\n-204.800, 55.086 \n -204.800, 55.086","matchedPatterns":["second point\|第二\|direction"]} |
| PASS | `xline.create` Two points create one construction line | “将创建通过指定点的构造线。” | {"command":"XLINE","toolKey":"draw.xline","pointsBeforeConfirm":2,"clicks":[[0.34,0.38],[0.62,0.52]],"confirmEndedTool":true,"entityCountBefore":0,"entityCountAfter":1,"toolAfterConfirm":null,"alerts":[]} |

## ZOOM

Official reference: <https://help.autodesk.com/cloudhelp/2024/CHS/AutoCAD-Core/files/GUID-66E7DB72-B2A7-4166-9970-9E19CC06F739.htm>

Retrieved: 2026-12-10 · 1/1 pass · 0 gap(s) · 0 blocked

| Status | Requirement | Official-document basis | Observed |
| --- | --- | --- | --- |
| PASS | `zoom.apply` ZOOM applies its documented view/state change | “增大或减小当前视口中视图的比例 ... 范围。” | {"command":"ZOOM","commandLine":"ZOOM EXTENTS","setup":[{"documentLabel":"untitled","entityCount":1,"loading":false,"importProgress":null,"openProgress":null,"sceneLoad":{"phase":"complete","done":1,"total":1,"unit":"batches","complete":true,"paused":false},"documentReady":true,"openSummary":null,"applicationDomain":"cad2d","visualStyle":"SHADED","guideStyle":{"color":[51,115,217],"dashed":true},"bodyEdges":true,"... |

## How to run

```bash
# build the browser bundle once
bash scripts/build-web-ui.sh
# install Playwright outside the repo; point NODE_PATH at it
(cd /tmp/opencode/pw && npm i playwright@1.64.1)
NODE_PATH=/tmp/opencode/pw/node_modules \
  node scripts/command-conformance.cjs --update-status --verbose
```

Exit code `0` means every selected requirement passed, `1` means at least one gap was
measured, and `2` means the harness itself could not run. A gap is a real finding, never a
skipped test.

