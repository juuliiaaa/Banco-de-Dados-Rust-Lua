function on_add(key, value)
    if key:match("^cpf_") then
        -- Verifica se tem exatamente 11 dígitos
        if not value:match("^%d%d%d%d%d%d%d%d%d%d%d$") then
            return {ok = false, value = nil, error_msg = "CPF deve conter exatamente 11 dígitos numéricos"}
        end
        
        -- Verifica se todos os dígitos são iguais (CPF inválido)
        local primeiro_digito = value:sub(1, 1)
        local todos_iguais = true
        for i = 2, 11 do
            if value:sub(i, i) ~= primeiro_digito then
                todos_iguais = false
                break
            end
        end
        if todos_iguais then
            return {ok = false, value = nil, error_msg = "CPF inválido: todos os dígitos são iguais"}
        end
        
        -- Cálculo dos dígitos verificadores
        local soma = 0
        for i = 1, 9 do
            soma = soma + tonumber(value:sub(i, i)) * (11 - i)
        end
        local resto = soma % 11
        local digito1 = resto < 2 and 0 or (11 - resto)
        
        soma = 0
        for i = 1, 10 do
            soma = soma + tonumber(value:sub(i, i)) * (12 - i)
        end
        resto = soma % 11
        local digito2 = resto < 2 and 0 or (11 - resto)
        
        -- Verifica se os dígitos conferem
        if tonumber(value:sub(10, 10)) == digito1 and 
           tonumber(value:sub(11, 11)) == digito2 then
            return {ok = true, value = value}
        else
            return {ok = false, value = nil, error_msg = "CPF inválido: dígitos verificadores não conferem"}
        end
        
    elseif key:match("^data_") then
        -- Verifica formato de data YYYY-MM-DD
        local y, m, d = value:match("^(%d%d%d%d)%-(%d%d)%-(%d%d)$")
        if not y then 
            return {ok = false, value = nil, error_msg = "Formato de data inválido. Use YYYY-MM-DD"} 
        end
        
        y, m, d = tonumber(y), tonumber(m), tonumber(d)
        
        -- Verificação de mês
        if m < 1 or m > 12 then
            return {ok = false, value = nil, error_msg = "Mês inválido. Deve estar entre 01 e 12"}
        end

        -- Verificação de dia
        if d < 1 or d > 31 then
            return {ok = false, value = nil, error_msg = "Dia inválido. Deve estar entre 01 e 31"}
        end
        
        return {ok = true, value = value}
    end
    
    return {ok = true, value = value}
end

function on_get(key, value)
    if key:match("^cpf_") then
        return {ok = true, value = value:sub(1,3) .. "." .. value:sub(4,6) .. "." .. value:sub(7,9) .. "-" .. value:sub(10,11)}
    elseif key:match("^data_") then
        local y, m, d = value:match("^(%d%d%d%d)%-(%d%d)%-(%d%d)$")
        return {ok = true, value = string.format("%02d/%02d/%04d", d, m, y)}
    end
    
    return {ok = true, value = value}
end