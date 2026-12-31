# Sidebar

ที่ต่าง ๆ ของแอป เรียงลงมาด้านข้าง `small` ให้เหลือแต่ไอคอน

<Example name="sidebar" :height="384" :width="520">

<<< ./examples/sidebar.tsx

</Example>

| Prop | คืออะไร |
|---|---|
| `items` | แต่ละอันมี `value` กับ `label` และมี `icon` `group` กับ `badge` ได้ |
| `value`, `onChange` | อยู่ที่ไหน และอยากไปไหน |
| `head`, `foot` | ของที่อยู่เหนือและใต้รายการ |
| `small` | เฉพาะไอคอน |

- ใส่แถบข้างกับหน้าไว้ใน `<div className="ui-beside">` ในแอปจริงให้สูงเท่าหน้าต่าง: `style={{ height: "100vh" }}`
