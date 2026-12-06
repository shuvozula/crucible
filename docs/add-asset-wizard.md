# Add Asset Wizard
We need to get rid of the old New-Asset form, and replace it with a new Add-Asset wizard, that will help create a new Asset.

- The wizard will be a user-friendly way to determine if a user wants a purchased Asset or a manufactured Asset, or etc.
- The wizard's first step will be to determine if the user wants to purchase an Asset, or manufacture one in-house, or do a subcontract / outsource

Assets are generally of these 3 types:
- Make: Manufactured in-house
-- we already have all the required fields in the Assets table for this.
- Buy: Purchased from vendor / COTS
-- we need to create new fields in Assets table for this, where an Asset can be purchased from another vendor, like a
3rd party like McMaster-Carr, NewEgg, Amazon, etc.
-- We'll need to capture the vendor-name, item-name, cost from their API, Item dimensions and any technical drawings, etc.
- Outsource : Make/Buy Asset sent to another vendor for a subcontract / outsourced job, which will get returned later to the factory/compay

The wizard will therefore have the following steps:
1. Pick Asset type: User selects from a bunch of radio-button choices (Make, Buy or Outsource)
2. If its Make, then give them following fields to enter values for:
2.a. Asset-Code, Name
2.b. Category will automatically become "Part Design" and Status = Design Draft
2.c. Present the user with an upload field to add the CAD drawing, so we need a new table field in Asset.drawings, which will be a BLOB field
2.d. Weight and Dimensions will automatically be popualated from that CAD drawing if available as metadata, otherwise the user will be required need to fill out those optional fields: weight and dimensions
2.e. Ask them to add a BOM, or create a new BOM (link to the new Bom page)
3. If its Buy, then give them the following fields to enter values:
3.a. Present a search box, with a list of vendors below.
3.b. For now, lets put into that list Amazon, NewEgg and McMasterCarr
3.c. Once use selects a vendor, then we need to present appropriate screens to choose the product, by letting the user jump into the vendor site, shop around, then ask them to paste the link to the product back into the wizard. That way, the wizard (hopefully its the product link, maybe there's some xml link or something that gives us direct access to the product dimensions, cost, notes, etc. This is something we need to research, on how to link up the external item to our Asset in our system)
3.d We capture the dimentions, item cost, etc. as data for the Asset table entry
4. If Outsource, lets skip this for now b/c we have to build out an "external-vendors" table with its own set of functionality, so that's outside scope atm
5. Unit of measure can be auto-filled based on the Buy/Purchase item's data retrieved from the external vendor (Amazon, McMasterCarr, etc.)
6. Present a summary review page with all the details captured, to make that entry into the database, a new entry for Asset
