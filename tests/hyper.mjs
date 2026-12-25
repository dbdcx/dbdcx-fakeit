// The functions in Hyper: SQL on the hyperdb-wasm of the SDK, which installs the extension like an application does.

export default ({ sql, assert, assertEqual }) => {
    describe('fakeit in Hyper', () => {
        it('generates a value for every row', async () => {
            const { rows } = await sql(`
                SELECT count(*), count(DISTINCT uuid), bool_and(email LIKE '%@%.%')
                FROM (
                    SELECT fakeit_uuid_v4() AS uuid, fakeit_contact_email() AS email FROM generate_series(1, 5000)
                ) AS t`);
            assertEqual(rows, [['5000', '5000', 'true']], 'the rows, the different UUIDs and the emails');
        });

        it('keeps to constant bounds', async () => {
            const { rows } = await sql(`
                SELECT min(x), max(x)
                FROM (SELECT fakeit_address_latitude_in_range(-20, 20) AS x FROM generate_series(1, 1000)) AS t`);
            const [min, max] = rows[0].map(Number);
            assert(min >= -20 && min < max && max <= 20, `from ${min} to ${max}`);
        });
    });
};
